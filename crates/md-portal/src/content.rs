//! Marketing-controlled content: named sections ("slots") of the public pages whose text
//! lives in the portal database, not in the binary, so it can be changed, previewed and
//! published without a rebuild or a deploy.
//!
//! * A **slot** is one section of one page ([`SLOTS`]). The page's code supplies a built-in
//!   text for it; that text shows until something is published for the slot.
//! * A slot can hold several **variants**, each drafted and published on its own:
//!   `default`, `for:<audience>` (the start page's `?for=` word), `state:<stage>` (where the
//!   person is in the journey) and `user:<email>` (one person). The most specific published
//!   variant wins: user, then state, then audience, then default, then the built-in text.
//! * Text may carry the tokens `{first_name}` and `{email}`.
//! * Text is **never** emitted as HTML. A `Line` slot is plain text; an `Inline` slot is one
//!   line that may carry `**bold**`, `` `code` `` and links; a `Rich` slot accepts paragraphs,
//!   `## headings`, `- lists`, bold, code and `[links](/path-or-https-url)`; everything else is
//!   escaped ([`render_rich`]).
//! * The built-in text of a slot lives in the registry ([`SLOTS`]), so the editor can show it
//!   and the pages and the editor cannot disagree. Four slots have a built-in text that
//!   depends on the audience or journey stage; their texts live in [`crate::start`].
//!
//! What is deliberately *not* a slot: the statements fixed by rulings (metadata only, off by
//!   default, never sold on the hosted plan, "shown only once" warnings for the proxy password
//!   and the migration key, the purge warning, invite-only and placeholder-price statements),
//!   every button, form label, table heading, error message and data value. A paragraph that
//!   mixes a marketing sentence with such a statement stays in code as a whole.
//!
//! Who may edit: administrators and **content editors** (a row in `content_editors`,
//! granted from `/admin`). Editors may draft and publish every slot except the legal ones
//! ([`LEGAL_SLOTS`]), which only an administrator publishes or removes.
//!
//! This module also serves the plain content pages that are nothing but slots
//! (`/about`, `/help`, `/contact`, `/privacy`, `/terms`, `/forgot-password`) and the admin
//! editor (`/admin/content`).

use crate::error::AppError;
use crate::handlers::{CurrentUser, MaybeUser};
use crate::start::{NextStep, Persona};
use crate::store::{Store, StoreError, User};
use crate::views::layout;
use crate::AppState;
use axum::extract::{Query, State};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use maud::{html, Markup};
use md_core::time::now_rfc3339;
use rusqlite::params;
use serde::Deserialize;
use std::collections::HashMap;

/// Schema of the content store (portal migration 2).
pub const MIGRATION_2: &str = "
CREATE TABLE IF NOT EXISTS content (
    slot       TEXT NOT NULL,
    variant    TEXT NOT NULL,
    draft      TEXT,
    published  TEXT,
    updated_at TEXT NOT NULL,
    updated_by TEXT NOT NULL,
    PRIMARY KEY (slot, variant)
);
";

/// Longest text of a `Line` slot.
pub const MAX_LINE_CHARS: usize = 400;
/// Longest text of a `Rich` slot.
pub const MAX_RICH_CHARS: usize = 40_000;

/// How a slot's text is rendered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// One line of plain text.
    Line,
    /// One line with `**bold**`, `` `code` `` and `[links](url)`, for a sentence that sits inside
    /// a paragraph, list item or box the page already provides.
    Inline,
    /// Paragraphs, headings, lists, bold, code and links.
    Rich,
}

impl Kind {
    /// Whether the text must be one line (`Line` and `Inline`).
    pub fn single_line(self) -> bool {
        matches!(self, Kind::Line | Kind::Inline)
    }
}

/// One marketing-controlled section of one page.
#[derive(Debug, Clone, Copy)]
pub struct Slot {
    /// The handle used in the editor and in the information architecture document.
    pub id: &'static str,
    /// The page the section is on.
    pub page: &'static str,
    /// What the section is, in words.
    pub label: &'static str,
    /// How it renders.
    pub kind: Kind,
    /// The text the page shows until something is published. `None` for the few sections
    /// whose built-in text depends on the audience or the stage of the journey (see
    /// [`crate::start::builtin_for_variant`]).
    pub builtin: Option<&'static str>,
}

const fn line(id: &'static str, page: &'static str, label: &'static str, builtin: &'static str) -> Slot {
    Slot { id, page, label, kind: Kind::Line, builtin: Some(builtin) }
}

const fn inline_(id: &'static str, page: &'static str, label: &'static str, builtin: &'static str) -> Slot {
    Slot { id, page, label, kind: Kind::Inline, builtin: Some(builtin) }
}

const fn rich(id: &'static str, page: &'static str, label: &'static str, builtin: &'static str) -> Slot {
    Slot { id, page, label, kind: Kind::Rich, builtin: Some(builtin) }
}

/// A `Line` slot whose built-in text varies with the audience or the journey stage.
const fn varies(id: &'static str, page: &'static str, label: &'static str) -> Slot {
    Slot { id, page, label, kind: Kind::Line, builtin: None }
}

const START: &str = "Start page /";
const PRIVATE: &str = "Private site /c/<handle>";
const ONB: &str = "Onboarding /onboarding";
const DASH: &str = "Dashboard /app";
const ACCT: &str = "Account /account";
const MIGRATE: &str = "Migration bundle (after export)";
const DATA: &str = "My data /account/data";
const BOXP: &str = "LocalDefender /localdefender";
const ORDERP: &str = "Order /order/<model>";
const ORDST: &str = "Order status /account/order";
const XFER: &str = "Transfer /account/transfer";
const NOTICES: &str = "System messages (Plans, Log in, Account)";

/// The legal slots: an editor may draft them, only an administrator publishes or removes them.
pub const LEGAL_SLOTS: [&str; 4] = ["PRIVACY-TITLE", "PRIVACY-BODY", "TERMS-TITLE", "TERMS-BODY"];

/// Whether `id` is a legal slot.
pub fn is_legal(id: &str) -> bool {
    LEGAL_SLOTS.contains(&id)
}

/// The built-in text of every information page, by slot.
const ABOUT_BODY: &str = "MineDefender lets you see, and decide about, the trail your devices leave on the internet.\n\nThe hosted service shows you which servers your devices contact, when, and how much data moves. It never looks inside your traffic and it never sells your data.\n\n[See how it works](/) or [read the lessons](/learn).";
const HELP_BODY: &str = "## Setting up a device\n\nYour proxy settings and step-by-step instructions for each kind of device are on the [Set up a device](/setup) page once your hosted container exists.\n\n## Nothing loads after I set the proxy\n\nThat is expected the first time. Every kind of connection starts switched off. Open your [dashboard](/app), find the notice for it and choose \"Enable egress\".\n\n## I lost my proxy password\n\nUse \"Show the password again\" on the [Set up a device](/setup) page. Each reveal is recorded in your account's audit trail.\n\n## Something else\n\nSee the [contact page](/contact).";
const CONTACT_BODY: &str = "Contact details have not been published yet.\n\nIf you were invited to try MineDefender, reply to the person who invited you.";
const PRIVACY_BODY: &str = "The privacy notice has not been written yet.\n\nWhat the service does today, in short:\n\n- It records connection metadata only: which host was contacted, when, and how many bytes moved.\n- It records nothing until you are logged in, have activated your container and have switched a kind of connection on.\n- It never reads inside your traffic.\n- The hosted plan never sells your data.\n- When you move your data to a LocalDefender, the hosted copy is purged and the purge is recorded.";
const TERMS_BODY: &str = "The terms of service have not been written yet.";
const FORGOT_BODY: &str = "Password reset by email is not available yet.\n\nIf you were invited to try MineDefender, ask the person who invited you to have your account reset. See also the [contact page](/contact).";

/// Every slot, in page order.
pub const SLOTS: &[Slot] = &[
    varies("START-HERO-KICKER", START, "Small line above the headline (differs for visitors and logged-in people)"),
    varies("START-HERO-HEADLINE", START, "Main headline (differs by audience: use for: variants)"),
    varies("START-HERO-LEAD", START, "Paragraph under the headline (differs by audience: use for: variants)"),
    line("START-REVEAL-TITLE", START, "Heading of the browser-disclosure panel", "What your browser just told this page"),
    line("START-REVEAL-INTRO", START, "Sentence above the disclosed details", "Any website can read these details without asking."),
    line("START-REVEAL-OUTRO", START, "Sentence below the disclosed details", "Add the list of servers your devices contact all day and you have a profile. That list is what MineDefender shows you."),
    line("START-HOW-TITLE", START, "Heading of \"How it works\"", "How it works"),
    line("START-HOW-1-TITLE", START, "Step 1 title", "Get your own container"),
    line("START-HOW-1-BODY", START, "Step 1 sentence", "Sign up and activate. You receive a private proxy address with a username and password that are yours alone."),
    line("START-HOW-2-TITLE", START, "Step 2 title", "Point a device at it"),
    line("START-HOW-2-BODY", START, "Step 2 sentence", "Enter the proxy settings on a browser, phone or laptop. Step-by-step instructions are provided for each."),
    line("START-HOW-3-TITLE", START, "Step 3 title", "Watch, learn, decide"),
    line("START-HOW-3-BODY", START, "Step 3 sentence", "Each new kind of connection appears on your dashboard, switched off. You choose what is allowed and what is recorded."),
    line("START-BENEFITS-TITLE", START, "Heading of \"What you get\"", "What you get"),
    line("START-BENEFIT-1-TITLE", START, "Benefit 1 title (see your footprint)", "See your own footprint"),
    line("START-BENEFIT-1-BODY", START, "Benefit 1 sentence", "Which hosts your devices reach, when, and how many bytes move, grouped by kind of connection."),
    line("START-BENEFIT-2-TITLE", START, "Benefit 2 title (understand it)", "Understand what it reveals"),
    line("START-BENEFIT-2-BODY", START, "Benefit 2 sentence", "A tracker's view built from your own connections, and short lessons on what that trail gives away."),
    line("START-BENEFIT-3-TITLE", START, "Benefit 3 title (the switches)", "You hold the switches"),
    line("START-BENEFIT-3-BODY", START, "Benefit 3 sentence", "Everything starts off. A new kind of connection is refused until you allow it, and every change can be undone."),
    line("START-BENEFIT-4-TITLE", START, "Benefit 4 title (it stays yours)", "It stays yours"),
    line("START-BENEFIT-4-BODY", START, "Benefit 4 sentence", "The hosted plan never sells your data (R1). Move it home to a LocalDefender when you want; the hosted copy is then purged, with an audited record."),
    line("START-PLANS-TITLE", START, "Heading above the plan cards", "Plans"),
    varies("NEXT-STEP-BODY", "Start page / and Plans", "Sentence in the \"Your next step\" panel (differs by stage: use state: variants)"),
    line("LEARN-TITLE", "Learn /learn", "Page heading", "Learn: what your connections give away"),
    line("LEARN-INTRO", "Learn /learn", "Paragraph under the heading", "Short lessons on what connection metadata is, what a tracker does with it, and what MineDefender does and does not do. The same lessons appear on your dashboard next to your own data."),
    line("PLANS-TITLE", "Plans /plans", "Page heading", "Plans"),
    rich("PLANS-INTRO", "Plans /plans", "Optional text above the plan cards (empty until you publish)", ""),
    line("SETUP-INTRO", "Set up a device /setup", "Paragraph under the heading", "Point each browser, phone or laptop you want to see at your own hosted container. You can come back to this page whenever you add a device."),
    line("ABOUT-TITLE", "About /about", "Page heading", "About MineDefender"),
    rich("ABOUT-BODY", "About /about", "Page text", ABOUT_BODY),
    line("HELP-TITLE", "Help /help", "Page heading", "Help"),
    rich("HELP-BODY", "Help /help", "Page text", HELP_BODY),
    line("CONTACT-TITLE", "Contact /contact", "Page heading", "Contact"),
    rich("CONTACT-BODY", "Contact /contact", "Page text", CONTACT_BODY),
    line("PRIVACY-TITLE", "Privacy notice /privacy", "Page heading", "Privacy notice"),
    rich("PRIVACY-BODY", "Privacy notice /privacy", "Page text (publish only after counsel's review)", PRIVACY_BODY),
    line("TERMS-TITLE", "Terms /terms", "Page heading", "Terms of service"),
    rich("TERMS-BODY", "Terms /terms", "Page text (publish only after counsel's review)", TERMS_BODY),
    line("FORGOT-TITLE", "Forgot password /forgot-password", "Page heading", "Forgot your password?"),
    rich("FORGOT-BODY", "Forgot password /forgot-password", "Page text", FORGOT_BODY),
    line("SIGNUP-TITLE", "Sign up /signup", "Page heading", "Create your account"),
    line("LOGIN-TITLE", "Log in /login", "Page heading", "Log in"),
    line("CHECKOUT-TITLE", "Confirm your plan /checkout/<plan>", "Page heading", "Confirm your plan"),
    line("CHECKOUT-EXPLAIN", "Confirm your plan /checkout/<plan>", "What pressing the button does", "Pressing the button starts a checkout with the payment processor (a simulator in this build, A-11: no money moves) and opens its payment page. Nothing is created until you press it."),
    line("PAYSTUB-TITLE", "Test payment /pay/test/<id>", "Page heading", "Test payment"),
    line("PAYSTUB-INTRO", "Test payment /pay/test/<id>", "Page introduction (test mode only)", "This stands in for the payment processor while the product is tried out. Check the plan and the amount below, then choose how this test ends."),
    line("PAYSTUB-NEXT", "Test payment /pay/test/<id>", "What happens next (test mode only)", "Pay sends you on to activation as a real payment would. Cancel brings you back to the plans and nothing is activated."),
    line("PAYRESULT-PENDING-TITLE", "Payment not completed /checkout/return", "Page heading", "Payment not completed"),
    line("PAYRESULT-PENDING-BODY", "Payment not completed /checkout/return", "Sentence after the processor's reported status", "Nothing was charged."),
    line("ACTIVATE-TITLE", "Activate /activate", "Heading of the confirmation page", "Create your hosted LocalDefender"),
    line("ACTIVATE-FULL-TITLE", "Activate /activate", "Heading when the hosted service is full", "The hosted service is full right now"),
    inline_("ACTIVATE-FULL-BODY", "Activate /activate", "Explanation when the hosted service is full", "We could not create your container because there is no room for another one at the moment. Nothing was created, and your payment and subscription are kept. Please try again later; you do not need to pay again."),
    line("ACTIVATE-READY-TITLE", "Activate /activate", "Heading once the container exists", "Your hosted container is ready"),
    line("ONB-TITLE", ONB, "Page heading", "Onboarding"),
    line("ONB-1-TITLE", ONB, "Step 1 title (shown in the progress strip and as the step heading)", "Set your device's HTTP proxy"),
    line("ONB-2-TITLE", ONB, "Step 2 title", "Verify"),
    line("ONB-2-DOWN", ONB, "Step 2: the container is not answering yet", "Your container is not answering yet — it is still starting. Refresh in a moment."),
    line("ONB-2-WAITING", ONB, "Step 2: no connection seen yet", "Nothing seen yet. With the proxy set on your device, open any web page — the box will notice the connection class and refuse it (default deny, R8) until you switch it on."),
    line("ONB-3-TITLE", ONB, "Step 3 title", "Your switches"),
    line("ONB-3-EGRESS", ONB, "Step 3: what the Egress switch means (follows the word \"Egress\")", "may this class of connection go through at all? Off means refused (default deny, R8) until you say yes, once (R7)."),
    line("ONB-3-CAPTURE", ONB, "Step 3: what the Capture switch means (follows the word \"Capture\")", "may the box keep the connection metadata of this class in your OreCart, so the tracker view can show you what a tracker would see (R21)? Yours to keep or delete (R2, R14)."),
    line("PRIVATE-TITLE", PRIVATE, "Page heading", "Your private MineDefender"),
    line("PRIVATE-INTRO", PRIVATE, "Paragraph under the heading", "This page belongs to you alone. Follow the four steps once on each phone, tablet or computer you want to see. It takes about three minutes per device."),
    line("PRIVATE-STEP-1-TITLE", PRIVATE, "Step 1 heading", "Which device are you setting up?"),
    line("PRIVATE-STEP-2-TITLE", PRIVATE, "Step 2 heading", "Your four details"),
    line("PRIVATE-STEP-2-INTRO", PRIVATE, "Step 2 sentence above the four details", "These are yours. You will type them in step 3. Tap one to select it for copying."),
    line("PRIVATE-STEP-3-TITLE", PRIVATE, "Step 3 heading ({device} becomes the chosen device's name)", "On your {device}, do this"),
    line("PRIVATE-STEP-3-NOTE", PRIVATE, "Step 3 note under the numbered steps (phone and Wi-Fi caveat)", "On a phone or tablet this applies to the Wi-Fi network you chose, not to mobile data. To stop using MineDefender later, go back to the same screen and turn the proxy off."),
    line("PRIVATE-STEP-4-TITLE", PRIVATE, "Step 4 heading", "Check it worked"),
    line("PRIVATE-CHECK-STARTING", PRIVATE, "Check: the service is still starting", "Your private service is still starting. Wait a minute; this box updates by itself."),
    line("PRIVATE-CHECK-WAITING", PRIVATE, "Check: nothing has arrived yet", "Nothing has arrived yet. Finish step 3, then on that device open any website."),
    inline_("PRIVATE-CHECK-WAITING-NORMAL", PRIVATE, "Check: nothing has arrived yet, second sentence", "The website will **not** open the first time. That is normal. Come back to this page and this box will have changed."),
    inline_("PRIVATE-CHECK-WORKS", PRIVATE, "Check: it works", "**It works.** Your private service is receiving connections."),
    inline_("PRIVATE-CHECK-WORKS-NEXT", PRIVATE, "Check: it works, what to do next", "Go to your dashboard and press **Enable egress** next to each site you want to use."),
    line("DASH-TITLE", DASH, "Page heading", "Your switchboard"),
    line("DASH-NOTICES-TITLE", DASH, "Heading of the notices section", "Notices"),
    line("DASH-NOTICES-EMPTY", DASH, "Notices: nothing pending", "No pending notices. A class seen for the first time is announced here, never as a pop-up (R41)."),
    line("DASH-SWITCH-TITLE", DASH, "Heading of the switchboard section", "Switchboard"),
    line("DASH-ACTIVITY-TITLE", DASH, "Heading of the recent-activity section", "Recent activity"),
    line("DASH-ACTIVITY-EMPTY", DASH, "Recent activity: nothing yet", "No activity yet."),
    line("DASH-TRACKER-TITLE", DASH, "Heading of the tracker-view section", "What a tracker would see"),
    line("DASH-LESSONS-TITLE", DASH, "Heading of the lessons section", "Lessons"),
    line("DASH-ASK-TITLE", DASH, "Heading of the ask section", "Ask"),
    line("DASH-ASK-HELP", DASH, "Help text under the question box", "Only your question and the names of the classes seen leave the box for the answer (R24)."),
    line("DASH-WAIT-TITLE", "Dashboard while the container starts", "Page heading", "Your container is starting"),
    line("DASH-WAIT-BODY", "Dashboard while the container starts", "Sentence after the hosting status", "This page refreshes every few seconds; the dashboard opens once the container is healthy."),
    line("ANSWER-TITLE", "Answer /app/ask", "Page heading", "Answer"),
    line("ACCT-TITLE", ACCT, "Page heading", "Account"),
    line("ACCT-SUBSCRIPTIONS-TITLE", ACCT, "Heading of the subscriptions section", "Subscriptions"),
    line("ACCT-CONTAINER-TITLE", ACCT, "Heading of the hosted-container section", "Hosted container"),
    line("ACCT-MIGRATE-TITLE", ACCT, "Heading of the migrate section", "Migrate my data to my LocalDefender"),
    inline_("ACCT-MIGRATE-EXPLAIN", ACCT, "Paragraph explaining the migration", "Your LocalDefender subscription is active. Export everything the hosted container gathered as an encrypted bundle (AES-256-GCM, R26 stand-in A-15), import it on the box's first-start page, then confirm here so the hosted copy is purged with an audited `hosting.purge` (R5). The audit chain continues on the box from a `restore` entry (R81)."),
    line("ACCT-PURGED-TITLE", ACCT, "Heading of the purged-containers section", "Purged containers"),
    line("ACCT-AUDIT-TITLE", ACCT, "Heading of the audit-trail section", "Audit trail"),
    line("MIGRATE-TITLE", MIGRATE, "Page heading", "Your migration bundle"),
    inline_("MIGRATE-STEP-1", MIGRATE, "Numbered step 1", "On your LocalDefender's first-start page, paste the key and upload the bundle."),
    inline_("MIGRATE-STEP-2", MIGRATE, "Numbered step 2", "The box verifies the audit chain and continues it from a `restore` entry (R81); your switchboard comes back as it was."),
    inline_("MIGRATE-STEP-3", MIGRATE, "Numbered step 3", "Then press the button below. The hosted copy is purged with an audited `hosting.purge` and your hosted subscription ends (R5)."),
    line("DATA-TITLE", DATA, "Page heading", "My data"),
    inline_("DATA-INTRO", DATA, "Paragraph under the heading", "Everything MineDefender holds for you is listed here, each part with a download you can open in a spreadsheet or a text editor. Nothing is sent anywhere; the files come straight to you. The proxy password, your login password and the keys of your container are never in them."),
    line("DATA-CONNECTIONS-TITLE", DATA, "Connections: heading", "Your connections"),
    inline_("DATA-CONNECTIONS-BODY", DATA, "Connections: what it is", "One row for every connection your devices made through your container: the host, the port, the kind of connection, the bytes sent and received, and when it started and ended. Never what was inside the connection."),
    line("DATA-SWITCHBOARD-TITLE", DATA, "Switchboard: heading", "Your switchboard"),
    inline_("DATA-SWITCHBOARD-BODY", DATA, "Switchboard: what it is", "Each kind of connection your container has seen, with its three switches and the notices still waiting for you."),
    line("DATA-AUDIT-TITLE", DATA, "Audit chain: heading", "Your container's audit chain"),
    inline_("DATA-AUDIT-BODY", DATA, "Audit chain: what it is", "Every recorded event of your container in order, each linked to the one before by its hash, with the container's own check that the chain is unbroken and a note on how to check it yourself."),
    line("DATA-SITE-TITLE", DATA, "Private site: heading", "Your private site"),
    inline_("DATA-SITE-BODY", DATA, "Private site: what it is", "What your private site itself keeps: your display name, your preferred device, whether you want to hear about new kinds of connection, and the names and kinds of the devices you listed there, with the day each was added."),
    line("DATA-ACCOUNT-TITLE", DATA, "Account: heading", "Your account"),
    inline_("DATA-ACCOUNT-BODY", DATA, "Account: what it is", "Your email, when you joined, your subscriptions, your payments, your containers, your LocalDefender orders with the delivery address you gave, and the audit trail of your account. No password and no card data."),
    line("DATA-EVERYTHING-TITLE", DATA, "Everything: heading", "Everything in one file"),
    inline_("DATA-EVERYTHING-BODY", DATA, "Everything: what it is", "All of the above in one JSON document, with the date it was made."),
    inline_("DATA-BUNDLE-EXPLAIN", DATA, "Paragraph about the encrypted migration bundle", "To move your data to your own LocalDefender you need the encrypted migration bundle, which is a different thing: it is encrypted with a key shown to you once, so these files cannot replace it. It is made from your [account page](/account) once your LocalDefender subscription is active."),
    line("DATA-NO-CONTAINER", DATA, "Sentence where a download needs a container you do not have", "You have no live container, so there is nothing to download here yet. This is the case before you activate one and after a migration has purged it."),
    line("BOX-TITLE", BOXP, "Page heading", "LocalDefender: your data on a device of your own"),
    inline_("BOX-LEAD", BOXP, "Paragraph under the heading", "LocalDefender is a device you own. It sits in your home network, and your data can move onto it from your hosted container."),
    line("BOX-BENEFIT-1-TITLE", BOXP, "Benefit 1 title", "A device that is yours"),
    inline_("BOX-BENEFIT-1-BODY", BOXP, "Benefit 1 sentence", "You own the box. It sits in your home network, not in ours."),
    line("BOX-BENEFIT-2-TITLE", BOXP, "Benefit 2 title", "Your data comes with you"),
    inline_("BOX-BENEFIT-2-BODY", BOXP, "Benefit 2 sentence", "Your switches and your past connections move from your hosted container onto the box. The hosted copy is then purged, and the purge is recorded."),
    line("BOX-BENEFIT-3-TITLE", BOXP, "Benefit 3 title", "You can see what we hold"),
    inline_("BOX-BENEFIT-3-BODY", BOXP, "Benefit 3 sentence", "After you log in, the My data page lists everything MineDefender holds for you, with a download of each part. The hosted plan never sells your data."),
    line("BOX-BENEFIT-4-TITLE", BOXP, "Benefit 4 title", "Moving is guided"),
    inline_("BOX-BENEFIT-4-BODY", BOXP, "Benefit 4 sentence", "A guided page takes you through exporting your data, importing it on the box and checking it before anything is removed from the hosted container."),
    line("BOX-MODELS-TITLE", BOXP, "Heading of the models", "Two models"),
    inline_("BOX-MODELS-INTRO", BOXP, "Paragraph above the models", "There are two LocalDefender models. The prices shown are placeholders; what each model contains will be announced."),
    line("BOX-TRANSFER-TITLE", BOXP, "Heading of the data-transfer section", "What happens to your hosted data"),
    inline_("BOX-TRANSFER-BODY", BOXP, "Paragraph about moving hosted data", "When your LocalDefender is with you, you export your data from your hosted container, import it on the box and check it is there. Only then is the hosted copy purged. The purge is permanent and recorded in your audit trail."),
    line("BOX-PACKAGE-TITLE", BOXP, "Heading of the ordering section", "Ordering, delivery and what comes in the box"),
    rich("BOX-PACKAGE-BODY", BOXP, "Ordering, delivery and package details", "Hardware details, delivery times, the countries we deliver to and warranty terms will be announced. This page does not promise any of them.\n\n## How to order\n\nChoose a model above, enter where it should be delivered and continue to payment. Once your payment is confirmed you can follow your order on your [order status page](/account/order)."),
    line("ORDER-TITLE", ORDERP, "Page heading", "Order your LocalDefender"),
    inline_("ORDER-INTRO", ORDERP, "Paragraph under the heading", "Tell us where it should be delivered, then continue to payment. Your order is placed when your payment is confirmed."),
    line("ORDER-ADDRESS-TITLE", ORDERP, "Heading of the address form", "Delivery address"),
    inline_("ORDER-NEXT-EXPLAIN", ORDERP, "What happens after the form", "Next you will see the payment page. Once your payment is confirmed your order appears on your order status page, where you can correct the address until the box has shipped. Your delivery address is kept in your MineDefender account only; it is not sent to the payment processor or to your hosted container."),
    line("ORDERSTATUS-TITLE", ORDST, "Page heading", "Your LocalDefender order"),
    inline_("ORDERSTATUS-NONE", ORDST, "Sentence when there is no order", "You have not ordered a LocalDefender."),
    inline_("ORDERSTATUS-PLACED", ORDST, "Current stage: ordered", "Your order is placed and waiting to be shipped. You can add or correct the delivery address until it ships."),
    inline_("ORDERSTATUS-SHIPPED", ORDST, "Current stage: shipped", "Your LocalDefender has been shipped. The delivery address can no longer be changed here."),
    inline_("ORDERSTATUS-DELIVERED", ORDST, "Current stage: delivered", "Your LocalDefender has been delivered. Move your data onto it when you are ready."),
    inline_("ORDERSTATUS-MOVED", ORDST, "Current stage: data moved", "Your data has been moved onto your LocalDefender and the hosted copy was purged."),
    line("ORDERSTATUS-ARRIVES-TITLE", ORDST, "Heading of the what-to-do-on-arrival panel", "What to do when it arrives"),
    inline_("ORDERSTATUS-ARRIVES-BODY", ORDST, "Body of the what-to-do-on-arrival panel", "Follow the guided transfer: export your data, import it on the box following the instructions supplied with it, check your data is there, then remove the hosted copy."),
    line("TRANSFER-TITLE", XFER, "Page heading", "Move your data to your LocalDefender"),
    inline_("TRANSFER-INTRO", XFER, "Paragraph under the heading", "This page takes you through moving your data from your hosted container onto your LocalDefender, one step at a time. Nothing is removed until the last step."),
    line("TRANSFER-STEP-1-TITLE", XFER, "Step 1 title", "Export your data"),
    inline_("TRANSFER-STEP-1-BODY", XFER, "Step 1 body", "Make an encrypted bundle of your hosted data. You are shown a migration key once; you need it, and the bundle file, in the next step. You can export again at any time: each export makes a new bundle and a new key."),
    line("TRANSFER-STEP-2-TITLE", XFER, "Step 2 title", "Import it on your LocalDefender"),
    inline_("TRANSFER-STEP-2-BODY", XFER, "Step 2 body", "The import is done on the box, following the instructions supplied with it. You need the bundle file and the key from step 1."),
    line("TRANSFER-STEP-3-TITLE", XFER, "Step 3 title", "Check your data is on the box"),
    inline_("TRANSFER-STEP-3-BODY", XFER, "Step 3 body", "After the import your LocalDefender shows a 12-character check code. Type it here. A match means everything in your export is on the box. If it does not match, stop here: the hosted copy is still untouched."),
    line("TRANSFER-STEP-4-TITLE", XFER, "Step 4 title", "Remove the hosted copy"),
    inline_("TRANSFER-STEP-4-BODY", XFER, "Step 4 body", "When you are sure your data is on the box, protect your privacy by removing the copy held on the hosted service. Tick the box and press the button below. Nothing is removed unless you do."),
    inline_("TRANSFER-UNAVAILABLE-NO-PLAN", XFER, "Sentence when there is no LocalDefender plan", "You do not have an active LocalDefender plan, so there is nothing to move your data to yet."),
    inline_("TRANSFER-UNAVAILABLE-NOTHING", XFER, "Sentence when no hosted container is left", "There is nothing to move: you have no hosted container, or your data was already moved and the hosted copy removed."),
    line("NOTICE-CANCELLED", NOTICES, "Payment was cancelled (?notice=cancelled)", "Payment cancelled; nothing was charged and no subscription was started."),
    line("NOTICE-SHIPS", NOTICES, "A LocalDefender plan is active (?notice=ships)", "Your LocalDefender ships. When it arrives, come back here and migrate your hosted data onto it."),
    line("NOTICE-ALREADY", NOTICES, "The plan is already active (?notice=already)", "You already have an active subscription of that plan."),
    line("NOTICE-MIGRATED", NOTICES, "Migration finished (?notice=migrated)", "Your hosted data was migrated and the hosted copy purged (audited hosting.purge)."),
    line("NOTICE-NO_SUBSCRIPTION", NOTICES, "No subscription yet (?notice=no_subscription)", "No active subscription yet — choose a plan first."),
    line("NOTICE-PENDING", NOTICES, "Payment not completed (?notice=pending)", "Payment not completed yet."),
    line("NOTICE-LOGGED_OUT", NOTICES, "Logged out (?notice=logged_out)", "You are logged out."),
    line("NOTICE-ONBOARDED", NOTICES, "Onboarding finished (?notice=onboarded)", "Onboarding complete."),
    line("NOTICE-PASSWORD_CHANGED", NOTICES, "Password changed (?notice=password_changed)", "Your password was changed. Every other device was signed out."),
];

/// The slot with this id, if it exists.
pub fn slot(id: &str) -> Option<&'static Slot> {
    SLOTS.iter().find(|s| s.id == id)
}

/// The built-in text of a slot that has exactly one; empty (and a debug assertion) for an
/// unknown slot or one whose built-in text varies.
pub fn builtin_of(id: &str) -> &'static str {
    let b = slot(id).and_then(|s| s.builtin);
    debug_assert!(b.is_some(), "slot {id} has no single built-in text");
    b.unwrap_or("")
}

/// Whether `variant` is one the resolver understands.
pub fn valid_variant(variant: &str) -> bool {
    if variant == "default" {
        return true;
    }
    if let Some(a) = variant.strip_prefix("for:") {
        return Persona::CHOICES.iter().any(|p| p.slug() == a);
    }
    if let Some(s) = variant.strip_prefix("state:") {
        return NextStep::ALL.iter().any(|n| n.slug() == s);
    }
    if let Some(e) = variant.strip_prefix("user:") {
        return e.len() <= 254 && e.contains('@') && !e.chars().any(|c| c.is_whitespace() || c.is_control()) && e == e.to_ascii_lowercase();
    }
    false
}

/// One stored row.
#[derive(Debug, Clone)]
pub struct Row {
    /// Slot id.
    pub slot: String,
    /// Variant key.
    pub variant: String,
    /// Text being worked on, not visible to the public.
    pub draft: Option<String>,
    /// Text the public sees.
    pub published: Option<String>,
    /// When the row last changed.
    pub updated_at: String,
    /// Email of the admin who changed it.
    pub updated_by: String,
}

/// Every stored row.
pub fn rows(store: &Store) -> Result<Vec<Row>, StoreError> {
    let conn = store.conn()?;
    let mut stmt = conn.prepare("SELECT slot, variant, draft, published, updated_at, updated_by FROM content ORDER BY slot, variant")?;
    let out = stmt
        .query_map([], |r| {
            Ok(Row { slot: r.get(0)?, variant: r.get(1)?, draft: r.get(2)?, published: r.get(3)?, updated_at: r.get(4)?, updated_by: r.get(5)? })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(out)
}

/// Save `body` as the draft of `(slot, variant)`; the published text is untouched.
pub fn save_draft(store: &Store, slot: &str, variant: &str, body: &str, by: &str) -> Result<(), StoreError> {
    store.conn()?.execute(
        "INSERT INTO content (slot, variant, draft, published, updated_at, updated_by) VALUES (?1, ?2, ?3, NULL, ?4, ?5)
         ON CONFLICT(slot, variant) DO UPDATE SET draft = excluded.draft, updated_at = excluded.updated_at, updated_by = excluded.updated_by",
        params![slot, variant, body, now_rfc3339(), by],
    )?;
    Ok(())
}

/// Save `body` and make it the published text of `(slot, variant)`.
pub fn publish(store: &Store, slot: &str, variant: &str, body: &str, by: &str) -> Result<(), StoreError> {
    store.conn()?.execute(
        "INSERT INTO content (slot, variant, draft, published, updated_at, updated_by) VALUES (?1, ?2, ?3, ?3, ?4, ?5)
         ON CONFLICT(slot, variant) DO UPDATE SET draft = excluded.draft, published = excluded.published, updated_at = excluded.updated_at, updated_by = excluded.updated_by",
        params![slot, variant, body, now_rfc3339(), by],
    )?;
    Ok(())
}

/// Remove `(slot, variant)`: the next less specific text shows again.
pub fn revert(store: &Store, slot: &str, variant: &str) -> Result<(), StoreError> {
    store.conn()?.execute("DELETE FROM content WHERE slot = ?1 AND variant = ?2", params![slot, variant])?;
    Ok(())
}

/// The content as one request sees it: the stored rows plus who is looking.
#[derive(Debug, Clone, Default)]
pub struct Content {
    rows: HashMap<(String, String), (Option<String>, Option<String>)>,
    variants: Vec<String>,
    first_name: String,
    email: String,
    preview: bool,
}

impl Content {
    /// Load the rows and fix the variant order for this viewer. `preview` shows drafts
    /// in place of published text; the caller grants it to admins only.
    pub fn load(store: &Store, user: Option<&User>, persona: Persona, step: NextStep, preview: bool) -> Result<Self, StoreError> {
        let rows = rows(store)?.into_iter().map(|r| ((r.slot, r.variant), (r.draft, r.published))).collect();
        Ok(Self::with_rows(rows, user, persona, step, preview))
    }

    fn with_rows(
        rows: HashMap<(String, String), (Option<String>, Option<String>)>,
        user: Option<&User>,
        persona: Persona,
        step: NextStep,
        preview: bool,
    ) -> Self {
        let mut variants = Vec::with_capacity(4);
        if let Some(u) = user {
            variants.push(format!("user:{}", u.email.to_ascii_lowercase()));
        }
        variants.push(format!("state:{}", step.slug()));
        if persona != Persona::General {
            variants.push(format!("for:{}", persona.slug()));
        }
        variants.push("default".to_owned());
        let email = user.map(|u| u.email.clone()).unwrap_or_default();
        let first_name = email.split('@').next().filter(|s| !s.is_empty()).unwrap_or("there").to_owned();
        Self { rows, variants, first_name, email, preview }
    }

    fn stored(&self, slot: &str) -> Option<&str> {
        self.variants.iter().find_map(|v| {
            let (draft, published) = self.rows.get(&(slot.to_owned(), v.clone()))?;
            if self.preview { draft.as_deref().or(published.as_deref()) } else { published.as_deref() }
        })
    }

    /// Whether something stored (not the built-in text) is showing for `slot`.
    pub fn is_overridden(&self, slot: &str) -> bool {
        self.stored(slot).is_some()
    }

    /// Whether drafts are shown in place of published text (an administrator's or editor's preview).
    pub fn is_preview(&self) -> bool {
        self.preview
    }

    /// The text of `slot` for this viewer, tokens filled in; `builtin` when nothing is stored.
    /// For the few slots whose built-in text varies; every other slot uses [`Content::slot_text`].
    pub fn text(&self, slot: &str, builtin: &str) -> String {
        self.stored(slot).unwrap_or(builtin).replace("{first_name}", &self.first_name).replace("{email}", &self.email)
    }

    /// A `Line` slot as escaped text, with a built-in text chosen by the caller.
    pub fn line(&self, slot: &str, builtin: &str) -> Markup {
        html! { (self.text(slot, builtin)) }
    }

    /// The text of a slot whose built-in text is in the registry.
    pub fn slot_text(&self, slot: &str) -> String {
        self.text(slot, builtin_of(slot))
    }

    /// A `Line` slot as escaped text; the built-in text comes from the registry.
    pub fn slot_line(&self, slot: &str) -> Markup {
        html! { (self.slot_text(slot)) }
    }

    /// A `Line` slot in which the page's own words replace placeholders such as `{device}`
    /// (the replacement is escaped like any text).
    pub fn slot_line_with(&self, slot: &str, replacements: &[(&str, &str)]) -> Markup {
        let mut t = self.slot_text(slot);
        for (key, value) in replacements {
            t = t.replace(key, value);
        }
        html! { (t) }
    }

    /// An `Inline` slot: one line with bold, code and links, no block around it.
    pub fn slot_inline(&self, slot: &str) -> Markup {
        inline(&self.slot_text(slot))
    }

    /// A `Rich` slot as paragraphs, headings, lists, bold, code and links.
    pub fn slot_rich(&self, slot: &str) -> Markup {
        render_rich(&self.slot_text(slot))
    }
}

enum Tok<'a> {
    Text(&'a str),
    Bold(&'a str),
    Code(&'a str),
    Link(&'a str, &'a str),
}

/// Only site-relative paths, `https://` and `mailto:` links are rendered as links.
fn safe_url(u: &str) -> bool {
    let clean = !u.is_empty() && !u.chars().any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '\'' || c == '<' || c == '>');
    clean && (u.starts_with("https://") || u.starts_with("mailto:") || (u.starts_with('/') && !u.starts_with("//")))
}

/// `[text](url)` at the start of `t`: the text, the url and the bytes consumed.
fn parse_link(t: &str) -> Option<(&str, &str, usize)> {
    let close = t.find("](")?;
    let text = t.get(1..close)?;
    let after = t.get(close + 2..)?;
    let end = after.find(')')?;
    let url = after.get(..end)?;
    if text.is_empty() || text.contains('[') || !safe_url(url) {
        return None;
    }
    Some((text, url, close + 2 + end + 1))
}

fn tokens(s: &str) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    let mut rest = s;
    while !rest.is_empty() {
        let next = [rest.find("**"), rest.find('['), rest.find('`')].into_iter().flatten().min();
        let Some(i) = next else {
            out.push(Tok::Text(rest));
            break;
        };
        if i > 0 {
            out.push(Tok::Text(&rest[..i]));
        }
        let tail = &rest[i..];
        if let Some(body) = tail.strip_prefix("**") {
            match body.find("**") {
                Some(end) if end > 0 => {
                    out.push(Tok::Bold(&body[..end]));
                    rest = &body[end + 2..];
                }
                _ => {
                    out.push(Tok::Text("**"));
                    rest = body;
                }
            }
        } else if let Some(body) = tail.strip_prefix('`') {
            match body.find('`') {
                Some(end) if end > 0 => {
                    out.push(Tok::Code(&body[..end]));
                    rest = &body[end + 1..];
                }
                _ => {
                    out.push(Tok::Text("`"));
                    rest = body;
                }
            }
        } else if let Some((text, url, used)) = parse_link(tail) {
            out.push(Tok::Link(text, url));
            rest = &tail[used..];
        } else {
            out.push(Tok::Text("["));
            rest = &tail[1..];
        }
    }
    out
}

fn inline(s: &str) -> Markup {
    html! {
        @for t in tokens(s) {
            @match t {
                Tok::Text(x) => { (x) }
                Tok::Bold(x) => { strong { (x) } }
                Tok::Code(x) => { code { (x) } }
                Tok::Link(text, url) => { a href=(url) { (text) } }
            }
        }
    }
}

/// Render `text` the way a slot of this `kind` shows it.
pub fn render_text(kind: Kind, text: &str) -> Markup {
    match kind {
        Kind::Line => html! { (text) },
        Kind::Inline => inline(text),
        Kind::Rich => render_rich(text),
    }
}

/// Render a `Rich` text. Blocks are separated by blank lines: a block of `- ` lines is a
/// list, a single `## ` line is a heading, anything else is a paragraph. Inside a block
/// `**bold**`, `` `code` `` and `[text](url)` are understood. All text is escaped.
pub fn render_rich(src: &str) -> Markup {
    let normalised = src.replace("\r\n", "\n");
    html! {
        @for block in normalised.split("\n\n") {
            @let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
            @if lines.is_empty() {
            } @else if lines.iter().all(|l| l.starts_with("- ")) {
                ul { @for l in &lines { li { (inline(&l[2..])) } } }
            } @else if lines.len() == 1 && lines[0].starts_with("## ") {
                h2 { (inline(&lines[0][3..])) }
            } @else {
                p { (inline(&lines.join(" "))) }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The plain content pages
// ---------------------------------------------------------------------------

/// A page that is a heading slot and a body slot (their built-in text is in [`SLOTS`]).
#[derive(Debug, Clone, Copy)]
pub struct InfoPage {
    /// Route.
    pub path: &'static str,
    /// Heading slot.
    pub title: &'static str,
    /// Body slot.
    pub body: &'static str,
    /// Legal text: a "not reviewed, not in force" notice shows until a body is published.
    pub legal: bool,
}

/// `/about`.
pub const ABOUT: InfoPage = InfoPage { path: "/about", title: "ABOUT-TITLE", body: "ABOUT-BODY", legal: false };
/// `/help`.
pub const HELP: InfoPage = InfoPage { path: "/help", title: "HELP-TITLE", body: "HELP-BODY", legal: false };
/// `/contact`.
pub const CONTACT: InfoPage = InfoPage { path: "/contact", title: "CONTACT-TITLE", body: "CONTACT-BODY", legal: false };
/// `/privacy`.
pub const PRIVACY: InfoPage = InfoPage { path: "/privacy", title: "PRIVACY-TITLE", body: "PRIVACY-BODY", legal: true };
/// `/terms`.
pub const TERMS: InfoPage = InfoPage { path: "/terms", title: "TERMS-TITLE", body: "TERMS-BODY", legal: true };
/// `/forgot-password`.
pub const FORGOT: InfoPage = InfoPage { path: "/forgot-password", title: "FORGOT-TITLE", body: "FORGOT-BODY", legal: false };

/// The plain content pages, for the footer and the tests.
pub const INFO_PAGES: [InfoPage; 6] = [ABOUT, HELP, CONTACT, PRIVACY, TERMS, FORGOT];

#[derive(Debug, Deserialize)]
struct PreviewQuery {
    preview: Option<String>,
}

/// Drafts are shown only to an administrator or content editor who asks with `?preview=1`.
pub fn wants_preview(user: Option<&User>, preview: Option<&str>) -> bool {
    preview == Some("1") && user.is_some_and(User::can_edit_content)
}

fn preview_banner(c: &Content) -> Markup {
    html! { @if c.preview { div.notice { "Preview: drafts are shown in place of published text. Only you can see this." } } }
}

fn info(state: &AppState, u: &MaybeUser, q: &PreviewQuery, p: InfoPage) -> Result<Response, AppError> {
    let (user, csrf) = match &u.0 {
        Some(cu) => (Some(&cu.user), Some(cu.csrf())),
        None => (None, None),
    };
    let step = if user.is_some() { NextStep::ChoosePlan } else { NextStep::Visitor };
    let c = Content::load(state.store(), user, Persona::General, step, wants_preview(user, q.preview.as_deref()))?;
    let title = c.slot_text(p.title);
    let page = layout(
        &title,
        user,
        csrf,
        html! {
            (preview_banner(&c))
            h1 { (title) }
            @if p.legal && !c.is_overridden(p.body) {
                div.notice { "Draft. This text has not been reviewed by counsel and is not in force." }
            }
            div.panel { (c.slot_rich(p.body)) }
        },
    );
    Ok(page.into_response())
}

async fn about(State(s): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    info(&s, &u, &q, ABOUT)
}
async fn help(State(s): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    info(&s, &u, &q, HELP)
}
async fn contact(State(s): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    info(&s, &u, &q, CONTACT)
}
async fn privacy(State(s): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    info(&s, &u, &q, PRIVACY)
}
async fn terms(State(s): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    info(&s, &u, &q, TERMS)
}
async fn forgot(State(s): State<AppState>, u: MaybeUser, Query(q): Query<PreviewQuery>) -> Result<Response, AppError> {
    info(&s, &u, &q, FORGOT)
}

// ---------------------------------------------------------------------------
// The admin editor
// ---------------------------------------------------------------------------

/// Administrators and content editors may use the editor.
fn editor_only(user: &CurrentUser) -> Result<(), AppError> {
    if user.user.can_edit_content() {
        Ok(())
    } else {
        Err(AppError::Forbidden("content editors and administrators only"))
    }
}

/// Publishing or removing a legal slot is for administrators; an editor may only draft it.
fn may_publish(user: &CurrentUser, slot_id: &str) -> bool {
    user.user.is_admin() || !is_legal(slot_id)
}

const LEGAL_REFUSAL: &str = "the privacy notice and the terms can be published or removed by an administrator only; an editor can save a draft for an administrator to publish";

fn status_of(r: &Row) -> &'static str {
    match (&r.draft, &r.published) {
        (Some(d), Some(p)) if d == p => "published",
        (Some(_), Some(_)) => "published, newer draft waiting",
        (Some(_), None) => "draft only",
        (None, Some(_)) => "published",
        (None, None) => "empty",
    }
}

fn edit_href(slot: &str, variant: &str) -> String {
    format!("/admin/content/edit?slot={}&variant={}", crate::error::urlencode(slot), crate::error::urlencode(variant))
}

/// `GET /admin/content` — every slot with its stored variants, grouped by page.
async fn admin_list(State(state): State<AppState>, user: CurrentUser) -> Result<Response, AppError> {
    editor_only(&user)?;
    let stored = rows(state.store())?;
    let page = layout(
        "Content",
        Some(&user.user),
        Some(user.csrf()),
        html! {
            h1 { "Content" }
            p { "Each row is one section of one page. A section shows its built-in text until you publish something for it; open a section to see its built-in text. Publishing takes effect on the next page load; nothing is rebuilt or redeployed." }
            @if !user.user.is_admin() {
                p.notice { "You are a content editor: you can save drafts and publish every section except the privacy notice and the terms, which an administrator publishes after you save a draft." }
            }
            div.panel {
                h2 { "Variants" }
                p { "Every section can have several versions, drafted and published separately. The most specific published one wins:" }
                ul {
                    li { code { "user:someone@example.com" } " — one person" }
                    li { code { "state:visitor" } ", " code { "state:member" } ", " code { "state:paid" } ", " code { "state:awaiting" } ", " code { "state:onboarding" } ", " code { "state:active" } " — where the person is in the journey" }
                    li { code { "for:family" } ", " code { "for:privacy" } ", " code { "for:curious" } " — the audience chosen on the start page" }
                    li { code { "default" } " — everyone else" }
                }
                p { "Text may contain " code { "{first_name}" } " and " code { "{email}" } ". To see drafts in place, add " code { "?preview=1" } " to a page address, for example " a href="/?preview=1" { "/?preview=1" } "." }
            }
            table {
                tr { th { "Page" } th { "Section" } th { "What it is" } th { "Stored versions" } th { "Add or edit" } }
                @for (i, s) in SLOTS.iter().enumerate() {
                    @if i == 0 || SLOTS[i - 1].page != s.page {
                        tr { th colspan="5" { (s.page) } }
                    }
                    tr {
                        td { (s.page) }
                        td { code { (s.id) } }
                        td {
                            (s.label)
                            @if s.kind == Kind::Rich { " " span.tag { "rich text" } }
                            @if s.kind == Kind::Inline { " " span.tag { "one line, bold and code allowed" } }
                            @if is_legal(s.id) { " " span.tag { "legal: administrator publishes" } }
                        }
                        td {
                            @let mine: Vec<&Row> = stored.iter().filter(|r| r.slot == s.id).collect();
                            @if mine.is_empty() { span.muted { "built-in text" } }
                            @for r in mine {
                                div { a href=(edit_href(&r.slot, &r.variant)) { code { (r.variant) } } " — " (status_of(r)) }
                            }
                        }
                        td {
                            form.inline method="get" action="/admin/content/edit" {
                                input type="hidden" name="slot" value=(s.id);
                                input type="text" name="variant" value="default" style="max-width:11rem";
                                " " button.btn.secondary.small type="submit" { "Edit" }
                            }
                        }
                    }
                }
            }
        },
    );
    Ok(page.into_response())
}

#[derive(Debug, Deserialize)]
struct EditQuery {
    slot: String,
    variant: Option<String>,
    saved: Option<String>,
}

/// The built-in text(s) of a slot, as the editor shows them.
fn builtin_panel(s: &Slot, variant: &str) -> Markup {
    let shown = |text: &str| {
        html! {
            @if text.is_empty() {
                p.muted { "(empty: the page shows nothing here until you publish text)" }
            } @else {
                pre style="white-space:pre-wrap;background:#fff;border:1px solid var(--line);border-radius:6px;padding:.6rem .8rem;margin:.3rem 0 .8rem" { (text) }
            }
        }
    };
    html! {
        div.panel {
            h2 { "Built-in text" }
            @if let Some(text) = s.builtin {
                p.muted { "What this section says today, until something is published for it:" }
                (shown(text))
            } @else {
                p.muted { "The built-in text of this section depends on the audience or on where the person is in the journey, so there is more than one." }
                @if let Some(text) = crate::start::builtin_for_variant(s.id, variant) {
                    p { "For " code { (variant) } ":" }
                    (shown(&text))
                } @else {
                    p.muted { "The variant being edited does not select one of them. All of them:" }
                    @for (who, text) in crate::start::builtin_variants(s.id) {
                        p { strong { (who) } }
                        (shown(&text))
                    }
                }
            }
        }
    }
}

/// `GET /admin/content/edit?slot=&variant=` — the editor of one version of one section.
async fn admin_edit(State(state): State<AppState>, user: CurrentUser, Query(q): Query<EditQuery>) -> Result<Response, AppError> {
    editor_only(&user)?;
    let s = slot(&q.slot).ok_or(AppError::NotFound)?;
    let variant = q.variant.as_deref().map(str::trim).filter(|v| !v.is_empty()).unwrap_or("default").to_ascii_lowercase();
    if !valid_variant(&variant) {
        return Err(AppError::BadRequest(format!("unknown variant {variant:?}; see the list on /admin/content")));
    }
    let row = rows(state.store())?.into_iter().find(|r| r.slot == s.id && r.variant == variant);
    let draft = row.as_ref().and_then(|r| r.draft.clone().or_else(|| r.published.clone())).unwrap_or_default();
    let can_publish = may_publish(&user, s.id);
    let page = layout(
        "Edit content",
        Some(&user.user),
        Some(user.csrf()),
        html! {
            h1 { "Edit " code { (s.id) } " · " code { (variant) } }
            p.muted { (s.page) " — " (s.label) }
            @if let Some(word) = q.saved.as_deref() {
                div.ok {
                    @match word {
                        "draft" => { "Draft saved. The public still sees the published text." }
                        "published" => { "Published. It is live now." }
                        _ => { "Saved." }
                    }
                }
            }
            (builtin_panel(s, &variant))
            div.panel {
                h2 { "Status" }
                @match &row {
                    Some(r) => { p { (status_of(r)) " · last changed " (r.updated_at) " by " (r.updated_by) } }
                    None => { p { "Nothing stored: the less specific text shows (another version, or the built-in text)." } }
                }
                @if let Some(p) = row.as_ref().and_then(|r| r.published.as_deref()) {
                    h2 { "Published now" }
                    @if s.kind == Kind::Rich { (render_rich(p)) } @else { p { (render_text(s.kind, p)) } }
                }
            }
            @if !can_publish {
                div.notice { "This is one of the legal texts. You can save a draft, but only an administrator can publish it or remove a version, after counsel's review." }
            }
            form method="post" action="/admin/content/save" {
                input type="hidden" name="csrf" value=(user.csrf());
                input type="hidden" name="slot" value=(s.id);
                input type="hidden" name="variant" value=(variant);
                label for="body" { "Text" }
                @if s.kind == Kind::Rich {
                    textarea id="body" name="body" rows="18" style="max-width:100%" { (draft) }
                    p.muted { "Blank line between paragraphs. \"## \" starts a heading, \"- \" a list item, **bold**, `code`, [link text](/path) or [link text](https://…)." }
                } @else if s.kind == Kind::Inline {
                    input type="text" id="body" name="body" value=(draft) maxlength=(MAX_LINE_CHARS) style="max-width:100%";
                    p.muted { "One line. **bold**, `code` and [link text](/path) are allowed." }
                } @else {
                    input type="text" id="body" name="body" value=(draft) maxlength=(MAX_LINE_CHARS) style="max-width:100%";
                    p.muted { "One line of plain text." }
                }
                p {
                    button.btn.secondary type="submit" name="action" value="draft" { "Save draft" } " "
                    @if can_publish {
                        button.btn type="submit" name="action" value="publish" { "Publish" } " "
                        @if row.is_some() { button.btn.danger type="submit" name="action" value="revert" { "Remove this version" } }
                    }
                }
            }
            p { a href="/admin/content" { "Back to all content" } }
        },
    );
    Ok(page.into_response())
}

#[derive(Debug, Deserialize)]
struct SaveForm {
    #[serde(default)]
    csrf: Option<String>,
    slot: String,
    variant: String,
    #[serde(default)]
    body: String,
    action: String,
}

/// `POST /admin/content/save` (CSRF) — save a draft, publish, or remove a version; audited.
/// Publishing or removing a legal slot is for administrators only.
async fn admin_save(State(state): State<AppState>, user: CurrentUser, Form(f): Form<SaveForm>) -> Result<Response, AppError> {
    user.check_csrf(f.csrf.as_deref())?;
    editor_only(&user)?;
    let s = slot(&f.slot).ok_or(AppError::NotFound)?;
    if !valid_variant(&f.variant) {
        return Err(AppError::BadRequest("unknown variant".to_owned()));
    }
    if matches!(f.action.as_str(), "publish" | "revert") && !may_publish(&user, s.id) {
        return Err(AppError::Forbidden(LEGAL_REFUSAL));
    }
    let body = f.body.replace("\r\n", "\n");
    let body = body.trim();
    let detail = format!("{} {}", s.id, f.variant);
    let saved = match f.action.as_str() {
        "revert" => {
            revert(state.store(), s.id, &f.variant)?;
            state.store().audit(Some(&user.user.id), "content.removed", Some(&detail))?;
            return Ok(Redirect::to("/admin/content").into_response());
        }
        "draft" | "publish" => {
            let max = if s.kind.single_line() { MAX_LINE_CHARS } else { MAX_RICH_CHARS };
            if body.is_empty() || body.chars().count() > max || (s.kind.single_line() && body.contains('\n')) {
                return Err(AppError::BadRequest(format!("the text must be 1 to {max} characters{}", if s.kind.single_line() { " on one line" } else { "" })));
            }
            if f.action == "publish" {
                publish(state.store(), s.id, &f.variant, body, &user.user.email)?;
                state.store().audit(Some(&user.user.id), "content.published", Some(&detail))?;
                "published"
            } else {
                save_draft(state.store(), s.id, &f.variant, body, &user.user.email)?;
                state.store().audit(Some(&user.user.id), "content.draft_saved", Some(&detail))?;
                "draft"
            }
        }
        _ => return Err(AppError::BadRequest("unknown action".to_owned())),
    };
    Ok(Redirect::to(&format!("{}&saved={saved}", edit_href(s.id, &f.variant))).into_response())
}

/// The routes of this module, merged into the portal router.
pub fn routes() -> Router<AppState> {
    Router::new()
        .route(ABOUT.path, get(about))
        .route(HELP.path, get(help))
        .route(CONTACT.path, get(contact))
        .route(PRIVACY.path, get(privacy))
        .route(TERMS.path, get(terms))
        .route(FORGOT.path, get(forgot))
        .route("/admin/content", get(admin_list))
        .route("/admin/content/edit", get(admin_edit))
        .route("/admin/content/save", post(admin_save))
}

#[cfg(test)]
mod unit {
    use super::*;

    #[test]
    fn rich_text_is_escaped_and_only_safe_links_become_links() {
        let html = render_rich("## Title\n\nHello **you** <script>alert(1)</script>\n\n- one\n- [two](/learn)\n\n[bad](javascript:alert(1)) [ok](https://example.com/x) [proto](//evil.example)").into_string();
        assert!(html.contains("<h2>Title</h2>"), "{html}");
        assert!(html.contains("<strong>you</strong>"), "{html}");
        assert!(!html.contains("<script>") && html.contains("&lt;script&gt;"), "{html}");
        assert!(html.contains("<ul><li>one</li><li><a href=\"/learn\">two</a></li></ul>"), "{html}");
        assert!(html.contains("<a href=\"https://example.com/x\">ok</a>"), "{html}");
        assert!(!html.contains("href=\"javascript:") && !html.contains("href=\"//evil"), "{html}");
    }

    #[test]
    fn variants_are_validated() {
        for ok in ["default", "for:family", "state:visitor", "state:active", "user:a@example.com"] {
            assert!(valid_variant(ok), "{ok}");
        }
        for bad in ["", "for:nobody", "state:nowhere", "user:nobody", "user:A@example.com", "user:a b@example.com", "other"] {
            assert!(!valid_variant(bad), "{bad}");
        }
    }

    #[test]
    fn inline_code_is_escaped_and_unbalanced_marks_stay_text() {
        let html = render_text(Kind::Inline, "Use `hosting.purge` and **bold** <i>x</i> `lonely and **open").into_string();
        assert!(html.contains("<code>hosting.purge</code>") && html.contains("<strong>bold</strong>"), "{html}");
        assert!(html.contains("&lt;i&gt;x&lt;/i&gt;") && !html.contains("<i>"), "{html}");
        assert!(html.contains("`lonely and **open"), "{html}");
        assert_eq!(render_text(Kind::Line, "a **b** `c`").into_string(), "a **b** `c`");
    }

    #[test]
    fn the_registry_is_consistent() {
        // Exactly the four audience- or stage-dependent slots have no single built-in text.
        let varying: Vec<&str> = SLOTS.iter().filter(|s| s.builtin.is_none()).map(|s| s.id).collect();
        assert_eq!(varying, ["START-HERO-KICKER", "START-HERO-HEADLINE", "START-HERO-LEAD", "NEXT-STEP-BODY"]);
        for s in SLOTS {
            let shape = s.id.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-' || c == '_');
            assert!(shape && !s.id.is_empty(), "{}", s.id);
            assert!(!s.page.is_empty() && !s.label.is_empty(), "{}", s.id);
            if let Some(b) = s.builtin {
                let max = if s.kind.single_line() { MAX_LINE_CHARS } else { MAX_RICH_CHARS };
                assert!(b.chars().count() <= max, "{} built-in text is longer than the editor accepts", s.id);
                assert!(!s.kind.single_line() || !b.contains('\n'), "{} built-in text must be one line", s.id);
                assert!(!b.is_empty() || s.id == "PLANS-INTRO", "{} has an empty built-in text", s.id);
            } else {
                assert!(crate::start::builtin_variants(s.id).len() >= 2, "{} has no wordings", s.id);
            }
        }
        for w in crate::views::NOTICE_WORDS {
            let s = slot(&crate::views::notice_slot(w)).expect("a slot per notice word");
            assert_eq!(s.kind, Kind::Line);
        }
        assert_eq!(SLOTS.iter().filter(|s| s.id.starts_with("NOTICE-")).count(), crate::views::NOTICE_WORDS.len());
        for id in LEGAL_SLOTS {
            assert!(slot(id).is_some(), "{id}");
        }
        // Pages that group slots keep them together, so the editor's page headings do not repeat.
        let mut seen: Vec<&str> = Vec::new();
        for s in SLOTS {
            if seen.last() != Some(&s.page) {
                assert!(!seen.contains(&s.page), "page {:?} is split in the registry", s.page);
                seen.push(s.page);
            }
        }
    }

    #[test]
    fn built_in_variants_are_selected_by_the_variant_being_edited() {
        use crate::start::{builtin_for_variant as one, builtin_variants as all};
        assert_eq!(one("START-HERO-HEADLINE", "default").as_deref(), Some("Own your data footprint"));
        assert_eq!(one("START-HERO-HEADLINE", "for:family").as_deref(), Some("See what your family's devices tell the internet"));
        assert_eq!(one("START-HERO-HEADLINE", "state:member"), None);
        assert_eq!(one("START-HERO-KICKER", "state:visitor").as_deref(), Some("MineDefender · your data, your switches"));
        assert_eq!(one("START-HERO-KICKER", "state:member").as_deref(), Some("Welcome back, {first_name}"));
        assert_eq!(one("START-HERO-KICKER", "default"), None);
        assert!(one("NEXT-STEP-BODY", "state:member").is_some_and(|t| t.starts_with("You have an account.")));
        assert_eq!(one("NEXT-STEP-BODY", "state:visitor").as_deref(), Some(""));
        assert_eq!(one("NEXT-STEP-BODY", "for:family"), None);
        assert_eq!(all("START-HERO-LEAD").len(), 4);
        assert_eq!(all("NEXT-STEP-BODY").len(), 6);
        assert!(all("START-HOW-TITLE").is_empty());
    }

    #[test]
    fn every_slot_id_is_unique_and_info_pages_use_real_slots() {
        for (i, s) in SLOTS.iter().enumerate() {
            assert!(SLOTS.iter().skip(i + 1).all(|o| o.id != s.id), "duplicate slot {}", s.id);
        }
        for p in INFO_PAGES {
            assert_eq!(slot(p.title).map(|s| s.kind), Some(Kind::Line), "{}", p.title);
            assert_eq!(slot(p.body).map(|s| s.kind), Some(Kind::Rich), "{}", p.body);
            assert_eq!(is_legal(p.title), p.legal);
            assert_eq!(is_legal(p.body), p.legal);
        }
    }
}
