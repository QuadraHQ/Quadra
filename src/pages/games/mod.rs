mod details_box;
mod join_by_link_row;
pub mod place_link;
mod region_row;
pub mod time_since;

use crate::backend;
use crate::components::boxes::boxes_page;
use crate::components::buttons::text_button;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::cover_grid::CoverGrid;
use crate::components::page_title::PageTitle;
use crate::components::play_action::PROPERTIES_THAT_DECIDE_PLAY_ACTION;
use crate::components::tabs::PageParts;
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::unfocus_on_outside_click;
use adw::prelude::*;
use details_box::DetailsBox;
use gtk::glib;
use join_by_link_row::join_by_link_row;
use region_row::preferred_region_row;

const PROPERTIES_THAT_DECIDE_COVERS: [&str; 6] = [
    "server-history",
    "shown-place-id",
    "game-art",
    "running-place",
    "text-size",
    "player-session",
];

pub fn games_page(state: &AppState) -> PageParts {
    let joining_group = adw::PreferencesGroup::builder()
        .title(tr!("Join a game"))
        .build();
    joining_group.add(&join_by_link_row(state));
    joining_group.add(&region_row(state));

    let covers = CoverGrid::new();
    let details = DetailsBox::new();
    covers.show_details(Some(details.widget.upcast_ref()));
    let no_games = no_games_group();
    let clear = clear_button(state);
    let parts: [&gtk::Widget; 4] = [
        joining_group.upcast_ref(),
        covers.upcast_ref(),
        no_games.upcast_ref(),
        clear.upcast_ref(),
    ];
    let page = boxes_page(&parts.map(Clone::clone));

    let decided_by: Vec<&str> = PROPERTIES_THAT_DECIDE_COVERS
        .into_iter()
        .chain(PROPERTIES_THAT_DECIDE_PLAY_ACTION)
        .collect();
    state.follow_properties(
        &decided_by,
        glib::clone!(
            #[weak]
            covers,
            move |state| {
                let games = state.server_history().recent_games();
                let shown = state.shown_game();
                no_games.set_visible(shown.is_none());
                clear.set_visible(shown.is_some());
                covers.set_visible(shown.is_some());
                let Some(shown) = shown else {
                    return;
                };
                details.show(state, &shown);
                let state_to_change = state.clone();
                covers.show(state, &games, Some(shown.id()), move |cover, place_id| {
                    keep_in_place(cover, || state_to_change.set_shown_place_id(place_id));
                });
            }
        ),
    );
    unfocus_on_outside_click(&page);
    load_regions_when_first_shown(&page, state);

    PageParts {
        header: PageTitle::new(tr!("Games")).upcast(),
        content: page.upcast(),
    }
}

fn region_row(state: &AppState) -> adw::ComboRow {
    let row = preferred_region_row(state);
    if backend::ROVALRA_IS_ENABLED {
        state.follow_properties(
            &["runtime"],
            glib::clone!(
                #[weak]
                row,
                move |state| {
                    let can_choose = state.can_choose_server();
                    row.set_sensitive(can_choose);
                    row.set_subtitle(if can_choose {
                        tr!("Quadra asks for a server here first, through RoValra")
                    } else {
                        tr!("Roblox chooses the server when it runs with Tetra")
                    });
                }
            ),
        );
        row.set_tooltip_text(Some(tr!(
            "Games started from Quadra join a server there, picked from RoValra's server list \
             (apis.rovalra.com). RoValra sees the game and the region, not your account."
        )));
    } else {
        row.set_sensitive(false);
        row.set_subtitle(tr!("Unavailable for now"));
    }
    row
}

fn no_games_group() -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.add(
        &adw::ActionRow::builder()
            .title(tr!("No games yet"))
            .subtitle(tr!("Games you join will show up here."))
            .build(),
    );
    group
}

fn clear_button(state: &AppState) -> gtk::Button {
    let button = text_button(tr!("Clear history"));
    button.set_halign(gtk::Align::Start);
    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| {
            let state = state.clone();
            confirm_destruction(
                button,
                tr!("Clear your game history?"),
                tr!("Quadra forgets the games and servers you joined, and their pictures."),
                tr!("Clear"),
                move || backend::forget_server_history(&state),
            );
        }
    ));
    button
}

fn keep_in_place(cover: &gtk::Overlay, change: impl FnOnce()) {
    let scroller = cover
        .ancestor(gtk::ScrolledWindow::static_type())
        .and_downcast::<gtk::ScrolledWindow>();
    let top_in = |scroller: &gtk::ScrolledWindow, cover: &gtk::Overlay| {
        cover
            .compute_point(scroller, &gtk::graphene::Point::zero())
            .map(|point| f64::from(point.y()))
    };
    let before = scroller
        .as_ref()
        .and_then(|scroller| top_in(scroller, cover));
    change();
    let (Some(scroller), Some(before)) = (scroller, before) else {
        return;
    };
    let has_laid_out = std::cell::Cell::new(false);
    cover.add_tick_callback(move |cover, _| {
        if !has_laid_out.replace(true) {
            return glib::ControlFlow::Continue;
        }
        if let Some(now) = top_in(&scroller, cover) {
            let position = scroller.vadjustment();
            position.set_value(position.value() + now - before);
        }
        glib::ControlFlow::Break
    });
}

fn load_regions_when_first_shown(page: &gtk::ScrolledWindow, state: &AppState) {
    let handler = std::rc::Rc::new(std::cell::Cell::new(None));
    let first_map = page.connect_map(glib::clone!(
        #[strong]
        state,
        #[strong]
        handler,
        move |page| {
            backend::load_regions(&state);
            if let Some(handler) = handler.take() {
                page.disconnect(handler);
            }
        }
    ));
    handler.set(Some(first_map));
}
