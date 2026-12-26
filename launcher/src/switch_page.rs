//! Who plays: the top bar's quick switch (a menu under the account chip) between signed-in
//! Microsoft accounts and offline names (`horizon_launcher::account::Accounts::offline`).
use super::servers_page::Field;
use super::*;
use horizon_launcher::account::Player;

/// One row in the top-bar account chip menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct AccountMenuRow {
    pub(super) uuid: String,
    pub(super) name: String,
    pub(super) subtitle: &'static str,
    pub(super) needs_sign_in: bool,
}

/// Builds the account chip menu rows, flagging cached accounts whose session requires sign-in.
pub(super) fn account_menu_rows(
    accounts: &[account::Account],
    auth_status: &HashMap<String, account::session::Status>,
) -> Vec<AccountMenuRow> {
    accounts
        .iter()
        .map(|a| {
            let needs_sign_in = auth_status
                .get(&a.uuid)
                .is_some_and(|s| s.state == account::session::State::SignInRequired);
            AccountMenuRow {
                uuid: a.uuid.clone(),
                name: a.name.clone(),
                subtitle: if needs_sign_in {
                    tr("Sign in again")
                } else {
                    tr("Microsoft")
                },
                needs_sign_in,
            }
        })
        .collect()
}

fn account_menu_subtitle_color(needs_sign_in: bool, t: &Theme) -> Hsla {
    if needs_sign_in {
        t.warn
    } else {
        t.muted
    }
}

/// One row in the top-bar account chip menu (Microsoft account or offline name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SwitchRow {
    pub(super) player: Player,
    pub(super) uuid: Option<String>,
    pub(super) name: String,
    pub(super) subtitle: &'static str,
    pub(super) needs_sign_in: bool,
}

impl Launcher {
    /// The chip's two lines: the name that plays, and how.
    pub(super) fn who_plays(&self) -> (String, &'static str) {
        match self.accounts.player() {
            Player::Microsoft(_) => (
                self.accounts
                    .selected()
                    .map_or_else(String::new, |a| a.name.clone()),
                tr("Microsoft account"),
            ),
            Player::Offline(name) => (name, tr("Offline")),
            Player::GameName => (
                self.offline_name.clone().unwrap_or_else(|| "Player".into()),
                tr("Offline"),
            ),
        }
    }

    pub(super) fn play_as(&mut self, uuid: &str) {
        self.play_as_player(Player::Microsoft(uuid.to_string()));
    }

    pub(super) fn play_as_player(&mut self, who: Player) {
        let mut accounts = Accounts::load();
        let done = accounts
            .play_as_player(account::store(), who)
            .and_then(|()| accounts.save());
        match done {
            Ok(()) => self.accounts = accounts,
            Err(e) => self.sign_in_state = Some(SignInState::Done(Err(e))),
        }
        self.account_menu = false;
    }

    /// Everyone the player can play as (Microsoft accounts, offline names, and the game's name).
    pub(super) fn switch_players(&self) -> Vec<SwitchRow> {
        let mut out: Vec<SwitchRow> =
            account_menu_rows(&self.accounts.accounts, &self.auth_status)
                .into_iter()
                .map(|row| SwitchRow {
                    player: Player::Microsoft(row.uuid.clone()),
                    uuid: Some(row.uuid),
                    name: row.name,
                    subtitle: row.subtitle,
                    needs_sign_in: row.needs_sign_in,
                })
                .collect();
        out.extend(self.accounts.offline.iter().map(|n| SwitchRow {
            player: Player::Offline(n.clone()),
            uuid: None,
            name: n.clone(),
            subtitle: tr("Offline"),
            needs_sign_in: false,
        }));
        out.push(SwitchRow {
            player: Player::GameName,
            uuid: None,
            name: self.offline_name.clone().unwrap_or_else(|| "Player".into()),
            subtitle: tr("Offline, the game's name"),
            needs_sign_in: false,
        });
        out
    }

    /// The menu under the account chip, while open.
    pub(super) fn account_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.account_menu {
            return None;
        }
        let t = self.theme;
        let now = self.accounts.player();
        let mut menu = div()
            .id("account-menu")
            .absolute()
            .top(px(46.))
            .right_0()
            .w(px(280.))
            .p(px(6.))
            .bg(t.surface)
            .flex()
            .flex_col()
            .occlude()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.account_menu = false;
                this.menu_closed_at = Some(event.position);
                cx.notify();
            }));
        for (i, row) in self.switch_players().into_iter().enumerate() {
            let chosen = row.player == now;
            let who = row.player;
            let subtitle_color = account_menu_subtitle_color(row.needs_sign_in, &t);
            menu = menu.child(
                div()
                    .id(SharedString::from(format!("account-pick-{i}")))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .h(px(46.))
                    .px(px(10.))
                    .rounded(px(theme::RADIUS))
                    .cursor_pointer()
                    .hover(move |s| s.bg(t.plate_soft))
                    .child(
                        self.profile_heads
                            .draw(row.uuid.as_deref(), 24., 0., self.scale, &t),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                text(theme::LABEL)
                                    .truncate()
                                    .text_color(t.ink)
                                    .child(row.name),
                            )
                            .child(
                                text(theme::CAPTION)
                                    .truncate()
                                    .text_color(subtitle_color)
                                    .child(row.subtitle),
                            ),
                    )
                    .when(chosen, |d| d.child(div().size(px(6.)).bg(t.accent)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.play_as_player(who.clone());
                        cx.notify();
                    })),
            );
        }
        menu = menu.child(div().my(px(6.)).h(px(1.)).bg(t.rule)).child(
            div()
                .id("account-manage")
                .flex()
                .items_center()
                .h(px(32.))
                .px(px(10.))
                .rounded(px(theme::RADIUS))
                .text_size(px(theme::LABEL.px))
                .text_color(t.muted)
                .cursor_pointer()
                .hover(move |s| s.bg(t.plate_soft).text_color(t.ink))
                .child(tr("Manage accounts"))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.account_menu = false;
                    this.go(Page::Settings);
                    cx.notify();
                })),
        );
        Some(gpui::deferred(menu).with_priority(1))
    }

    fn add_offline_name(&mut self) {
        let name = self.servers.value(Field::OfflineName).trim().to_string();
        if name.is_empty() {
            return;
        }
        self.play_as_player(Player::Offline(name));
        if !matches!(self.sign_in_state, Some(SignInState::Done(Err(_)))) {
            self.servers.text(Field::OfflineName).set(String::new());
        }
    }

    /// Forgets an offline name and its skin.
    pub(super) fn forget_offline(&mut self, name: &str) {
        let mut accounts = Accounts::load();
        if accounts
            .remove_offline(name, &horizon_launcher::skins::dir())
            .is_ok()
            && accounts.save().is_ok()
        {
            self.accounts = accounts;
        }
    }

    /// Enter in the offline name field.
    pub(super) fn offline_name_enter(&mut self) {
        self.add_offline_name();
    }

    /// Settings' rows for the offline names, after the Microsoft accounts: each with Play as
    /// and Forget, then a field to add one.
    pub(super) fn offline_rows(&mut self, mut n: usize, cx: &mut Context<Self>) -> (Div, usize) {
        let t = self.theme;
        let mut rows = div().flex().flex_col();
        let now = self.accounts.player();
        for (i, name) in self.accounts.offline.clone().into_iter().enumerate() {
            let plays = now == Player::Offline(name.clone());
            let mut actions = div().flex().gap(px(4.));
            if !plays {
                let who = Player::Offline(name.clone());
                actions = actions.child(
                    button(format!("offline-play-{i}"), "Play as", Kind::Secondary, &t).on_click(
                        cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.play_as_player(who.clone());
                            cx.notify();
                        }),
                    ),
                );
            }
            let dressed = name.clone();
            actions = actions.child(
                button(format!("offline-skin-{i}"), "Skin…", Kind::Ghost, &t).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.open_skin(dressed.clone());
                        cx.notify();
                    }),
                ),
            );
            let forget = name.clone();
            actions = actions.child(
                button(format!("offline-forget-{i}"), "Forget", Kind::Ghost, &t).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.forget_offline(&forget);
                        cx.notify();
                    }),
                ),
            );
            n += 1;
            rows = rows.child(index_row(
                n,
                name,
                Some(
                    div()
                        .child(tr(if plays {
                            "Offline name · plays"
                        } else {
                            "Offline name"
                        }))
                        .into_any_element(),
                ),
                Some(actions.into_any_element()),
                &t,
            ));
        }
        rows = rows.children(self.skin_panel(cx));
        if let Some(made_up) = self.offline_name.clone() {
            let plays = now == Player::GameName;
            n += 1;
            rows = rows.child(index_row(
                n,
                made_up,
                Some(
                    div()
                        .child(tr(if plays {
                            "Offline name · the game's own · plays"
                        } else {
                            "Offline name · the game's own"
                        }))
                        .into_any_element(),
                ),
                Some(
                    button("game-name-new", "New name", Kind::Ghost, &t)
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            match instances::new_player_name() {
                                Ok(name) => this.offline_name = Some(name),
                                Err(e) => this.sign_in_state = Some(SignInState::Done(Err(e))),
                            }
                            cx.notify();
                        }))
                        .into_any_element(),
                ),
                &t,
            ));
        }
        n += 1;
        let add = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(self.field(Field::OfflineName, tr("A name, 3 to 16 letters"), 220., cx))
            .child(
                button("offline-add", "Add", Kind::Secondary, &t).on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.add_offline_name();
                        cx.notify();
                    },
                )),
            );
        rows = rows.child(index_row(
            n,
            tr("Offline name"),
            Some(
                div()
                    .child(tr(
                        "Play offline under another name, and switch from the top bar. Online \
                         servers don't take offline names.",
                    ))
                    .into_any_element(),
            ),
            Some(add.into_any_element()),
            &t,
        ));
        (rows, n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_account(uuid: &str, name: &str) -> account::Account {
        account::Account {
            uuid: uuid.into(),
            name: name.into(),
            skin: None,
            cape: None,
        }
    }

    fn test_status(state: account::session::State) -> account::session::Status {
        account::session::Status {
            state,
            expires_at: None,
            message: String::new(),
        }
    }

    #[test]
    fn signed_out_accounts_carry_warning_subtitle_in_chip_menu() {
        let accounts = vec![
            test_account("11111111111111111111111111111111", "Alex"),
            test_account("22222222222222222222222222222222", "Steve"),
            test_account("33333333333333333333333333333333", "Kai"),
        ];
        let auth_status = HashMap::from([
            (
                "11111111111111111111111111111111".into(),
                test_status(account::session::State::Ready),
            ),
            (
                "22222222222222222222222222222222".into(),
                test_status(account::session::State::SignInRequired),
            ),
        ]);

        let rows = account_menu_rows(&accounts, &auth_status);
        let t = theme::from_settings(&Settings::default(), gpui::WindowAppearance::Dark);

        assert_eq!(rows.len(), 3);

        assert!(!rows[0].needs_sign_in);
        assert_eq!(rows[0].subtitle, tr("Microsoft"));
        assert_eq!(
            account_menu_subtitle_color(rows[0].needs_sign_in, &t),
            t.muted
        );

        assert!(rows[1].needs_sign_in);
        assert_eq!(rows[1].subtitle, tr("Sign in again"));
        assert_eq!(
            account_menu_subtitle_color(rows[1].needs_sign_in, &t),
            t.warn
        );

        assert!(!rows[2].needs_sign_in);
        assert_eq!(rows[2].subtitle, tr("Microsoft"));
        assert_eq!(
            account_menu_subtitle_color(rows[2].needs_sign_in, &t),
            t.muted
        );
    }
}
