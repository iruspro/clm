//! **The terminal UI**, laid out as The Elm Architecture on top of [`tea`].
//!
//! [`App`] is the root model. It holds one page at a time and does little but
//! forward `update`, `view` and `subscriptions` to it, relabelling the page's
//! messages as its own; a route change swaps the page for another. The runtime
//! runs the resulting commands against a [`Ctx`] on a background thread, so a
//! database read never blocks a keystroke.

mod page;
mod router;

use ratatui::Frame;
use ratatui::layout::Rect;
use tea::browser::navigation;
use tea::core::Publisher;
use tea::{ElmModel, World};

use crate::app::router::Route;
use crate::ctx::Ctx;

/// The root model: whichever page the window is on.
#[derive(Debug)]
pub struct App {
    /// The page on screen. Swapped wholesale on a route change, so a page
    /// keeps no state once it is left.
    page: Page,
}

/// One page's model, tagged by which page it is.
#[derive(Debug)]
enum Page {
    Home(page::home::Model),
    Help(page::help::Model),
    Accounts(page::accounts::Model),
    Account(page::account::Model),
    Group(page::group::Model),
    Journal(page::journal::Model),
    Transaction(page::transaction::Model),
    // Transactions,
    // Account(Uuid),
    // Transaction(Uuid),
}

impl Page {
    /// Builds the page `route` points at, and the command that fills it.
    fn open(route: Route) -> (Self, Cmd<Msg>) {
        match route {
            Route::Home => {
                let (page, cmd) = page::home::Model::init();
                (Page::Home(page), cmd.map(Msg::Home))
            }
            Route::Help => {
                let (page, cmd) = page::help::Model::init();
                (Page::Help(page), cmd.map(Msg::Help))
            }
            Route::Accounts(view) => {
                let (page, cmd) = page::accounts::Model::init(view);
                (Page::Accounts(page), cmd.map(Msg::Accounts))
            }
            Route::Account(id) => {
                let (page, cmd) = page::account::Model::init(id);
                (Page::Account(page), cmd.map(Msg::Account))
            }
            Route::Group(id) => {
                let (page, cmd) = page::group::Model::init(id);
                (Page::Group(page), cmd.map(Msg::Group))
            }
            Route::Journal => {
                let (page, cmd) = page::journal::Model::init();
                (Page::Journal(page), cmd.map(Msg::Journal))
            }
            Route::Transaction { id, from } => {
                let (page, cmd) = page::transaction::Model::init(id, from);
                (Page::Transaction(page), cmd.map(Msg::Transaction))
            }
        }
    }
}

impl App {
    /// Returns the route the app opens at.
    pub fn start() -> Route {
        Route::home()
    }

    /// Builds the root model showing `route`.
    pub fn init(route: Route) -> (Self, Cmd<Msg>) {
        let (page, cmd) = Page::open(route);
        (Self { page }, cmd)
    }
}

impl ElmModel<Clm> for App {
    type Msg = Msg;

    fn update(&mut self, msg: Msg) -> Cmd<Msg> {
        match (msg, &mut self.page) {
            (Msg::RequestedRoute(route), _) => navigation::push_route(route),
            (Msg::ChangedRoute(route), _) => {
                let (page, cmd) = Page::open(route);
                self.page = page;
                cmd
            }
            (Msg::Home(msg), Page::Home(model)) => model.update(msg).map(Msg::Home),
            (Msg::Help(msg), Page::Help(model)) => model.update(msg).map(Msg::Help),
            (Msg::Accounts(msg), Page::Accounts(model)) => model.update(msg).map(Msg::Accounts),
            (Msg::Account(msg), Page::Account(model)) => model.update(msg).map(Msg::Account),
            (Msg::Group(msg), Page::Group(model)) => model.update(msg).map(Msg::Group),
            (Msg::Journal(msg), Page::Journal(model)) => model.update(msg).map(Msg::Journal),
            (Msg::Transaction(msg), Page::Transaction(model)) => {
                model.update(msg).map(Msg::Transaction)
            }
            // Disregard messages that arrived for the wrong page.
            (_, _) => Cmd::none(),
        }
    }

    fn view(&self, frame: &mut Frame, area: Rect) {
        match &self.page {
            Page::Home(model) => model.view(frame, area),
            Page::Help(model) => model.view(frame, area),
            Page::Accounts(model) => model.view(frame, area),
            Page::Account(model) => model.view(frame, area),
            Page::Group(model) => model.view(frame, area),
            Page::Journal(model) => model.view(frame, area),
            Page::Transaction(model) => model.view(frame, area),
        }
    }

    fn subscriptions(&self, publisher: Publisher) -> Cmd<Self::Msg> {
        match &self.page {
            Page::Home(model) => model.subscriptions(publisher).map(Msg::Home),
            Page::Help(model) => model.subscriptions(publisher).map(Msg::Help),
            Page::Accounts(model) => model.subscriptions(publisher).map(Msg::Accounts),
            Page::Account(model) => model.subscriptions(publisher).map(Msg::Account),
            Page::Group(model) => model.subscriptions(publisher).map(Msg::Group),
            Page::Journal(model) => model.subscriptions(publisher).map(Msg::Journal),
            Page::Transaction(model) => model.subscriptions(publisher).map(Msg::Transaction),
        }
    }
}

/// The world this app runs in: its routes are `Route`, its context a [`Ctx`].
pub struct Clm;

impl World for Clm {
    type Route = Route;
    type Ctx = Ctx;
}

/// A [`tea`] command in this app's world, so only the message type is left to
/// name.
pub type Cmd<Msg> = tea::core::Cmd<Clm, Msg>;

/// Everything the root model answers to: the two route messages, and each
/// page's own wrapped up.
#[derive(Debug)]
pub enum Msg {
    /// A page asked to navigate somewhere; the app pushes it onto the history.
    RequestedRoute(Route),
    /// The window has moved, so the page it names is built afresh.
    ChangedRoute(Route),
    /// For the home page.
    Home(page::home::Msg),
    /// For the help page.
    Help(page::help::Msg),
    /// For the accounts screen.
    Accounts(page::accounts::Msg),
    /// For one account's screen.
    Account(page::account::Msg),
    /// For one group's screen.
    Group(page::group::Msg),
    /// For the journal.
    Journal(page::journal::Msg),
    /// For one journal entry's screen.
    Transaction(page::transaction::Msg),
}
