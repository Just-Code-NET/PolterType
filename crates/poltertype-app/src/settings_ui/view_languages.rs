//! The Languages pane.
//!
//! Two questions, answered in this order:
//!
//! 1. *Does PolterType understand the keyboards I type on?* — the layouts
//!    the OS reports, each with the state of its dictionary and, when a
//!    dictionary can be downloaded, the button to get it.
//! 2. *What else can it do?* — every language in the catalog, grouped by
//!    region and searchable, for people who are about to add a keyboard.
//!
//! A dictionary is what lets PolterType tell a word from noise, so a
//! keyboard without one is the one thing on this pane worth a call to
//! action; everything else is information.

use iced::widget::{Column, Row, Space, Text, TextInput, checkbox::Checkbox};
use iced::{Alignment, Element, Length};

use poltertype_core::i18n::{tr, tr_args};
use poltertype_core::languages::{DictionaryState, Language, REGIONS, Region};

use super::enums::Message;
use super::pack_ui::{PackIndex, PackJob, megabytes};
use super::state::SettingsApp;
use super::theme::{self, font_bold};
use super::widgets::{action, button_run, card, divider, pane_header, section_title, tip};

/// A row's right-hand side: what the user can do about this dictionary.
enum Offer {
    /// Nothing to do; the text says why.
    None,
    Download {
        stem: String,
        /// Size to show on the button, once the index is known.
        mb: Option<u64>,
    },
    Remove {
        stem: String,
    },
}

impl SettingsApp {
    pub(super) fn view_languages(&self) -> Element<'_, Message> {
        let b = self.brand();
        let subtitle = tr(
            "languages.subtitle2",
            "PolterType works with the keyboards enabled in your system. \
             A dictionary lets it recognise words in a language; where one \
             is not installed you can download it here.",
        )
        .to_owned();

        let mut col = Column::new().spacing(14).push(pane_header(
            b,
            tr("languages.languages", "Languages"),
            subtitle,
        ));

        col = col.push(self.keyboards_card());
        if !self.catalog.is_empty() {
            col = col.push(self.catalog_card());
        }
        col.push(tip(
            b,
            tr_args(
                "languages.privacy2",
                "Dictionaries for your keyboards are downloaded by themselves \
                 from this project's GitHub releases, checked against a \
                 signature and stored in {}. Others only when you press a \
                 button. Nothing about you is sent; switching off automatic \
                 downloads (General → Updates) stops the first part.",
                &[&poltertype_core::languages::packs_dir()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()],
            ),
        ))
        .into()
    }

    /// How many of the user's own keyboards could have a dictionary and do not.
    pub(super) fn keyboards_missing_dictionary(&self) -> usize {
        self.os_layouts
            .iter()
            .filter_map(|id| self.language_of(id.as_str()))
            .filter(|l| self.state_of(l) == DictionaryState::Available)
            .count()
    }

    // ── "Your keyboards" ────────────────────────────────────────────────

    fn keyboards_card(&self) -> Element<'_, Message> {
        let b = self.brand();
        let allow_list = &self.settings.languages.active;
        let implicit_all = allow_list.is_empty();

        let mut col = Column::new().spacing(12).push(section_title(
            b,
            tr("languages.your_keyboards", "Your keyboards"),
        ));

        if self.os_layouts.is_empty() {
            return card(
                col.push(
                    Text::new(tr(
                        "ui.no_os_layouts",
                        "No OS layouts detected. Add languages in your system's keyboard \
                     settings, then reopen this window.",
                    ))
                    .size(13)
                    .color(b.muted),
                ),
            );
        }

        // The one call to action that matters: keyboards that cannot yet
        // recognise a word.
        let missing: Vec<String> = self
            .os_layouts
            .iter()
            .filter_map(|id| self.language_of(id.as_str()))
            .filter(|l| self.state_of(l) == DictionaryState::Available)
            .filter(|l| !self.packs.jobs.contains_key(&l.dictionary))
            .map(|l| l.dictionary.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        if !missing.is_empty() {
            let label = tr_args(
                "languages.get_missing",
                "Download dictionaries for my keyboards ({})",
                &[&missing.len().to_string()],
            );
            col = col.push(
                Row::new()
                    .spacing(12)
                    .align_y(Alignment::Center)
                    .push(action(label, Some(Message::PackDownloadMany(missing))))
                    .push(
                        Text::new(tr(
                            "languages.get_missing_why",
                            "Without one, PolterType can only judge a word by its letters.",
                        ))
                        .size(12)
                        .color(b.muted),
                    ),
            );
        }

        for (i, id) in self.os_layouts.iter().enumerate() {
            if i > 0 {
                col = col.push(divider());
            }
            let lang = self.language_of(id.as_str());
            let (title, subtitle) = match lang {
                Some(l) if l.name != l.english => (l.name.clone(), l.english.clone()),
                Some(l) => (l.name.clone(), String::new()),
                None => (id.as_str().to_owned(), String::new()),
            };
            let mut head = Row::new()
                .spacing(8)
                .align_y(Alignment::Center)
                .push(Text::new(title).size(14).font(font_bold()).color(b.ink));
            if !subtitle.is_empty() {
                head = head.push(Text::new(subtitle).size(12).color(b.muted));
            }
            head = head.push(Text::new(id.as_str().to_owned()).size(11).color(b.muted));

            let is_active = implicit_all || allow_list.contains(id);
            let is_ignored = self.settings.languages.ignored.contains(id);
            let toggles = Row::new()
                .spacing(18)
                .align_y(Alignment::Center)
                .push(
                    Checkbox::new(is_active)
                        .label(tr("languages.active", "Active"))
                        .text_size(13)
                        .on_toggle({
                            let id = id.clone();
                            move |flag| Message::LanguageToggled(id.clone(), flag)
                        }),
                )
                .push(
                    Checkbox::new(is_ignored)
                        .label(tr("languages.ignore", "Ignore"))
                        .text_size(13)
                        .on_toggle({
                            let id = id.clone();
                            move |flag| Message::LanguageIgnoreToggled(id.clone(), flag)
                        }),
                );

            let status: Element<'_, Message> = match lang {
                Some(l) => self.status_row(l, false),
                None => Text::new(tr(
                    "languages.not_in_catalog",
                    "Not one of the bundled languages; only a user-supplied layout can handle it.",
                ))
                .size(12)
                .color(b.muted)
                .into(),
            };

            col = col.push(
                Column::new()
                    .spacing(6)
                    .push(head)
                    .push(status)
                    .push(toggles),
            );
        }
        card(col)
    }

    // ── "All languages" ─────────────────────────────────────────────────

    fn catalog_card(&self) -> Element<'_, Message> {
        let b = self.brand();
        let filter = self.packs.filter.trim().to_lowercase();
        let matches = |l: &Language| {
            filter.is_empty()
                || l.name.to_lowercase().contains(&filter)
                || l.english.to_lowercase().contains(&filter)
                || l.id.to_lowercase().contains(&filter)
        };

        let mut col = Column::new()
            .spacing(10)
            .push(section_title(b, tr("languages.all", "All languages")))
            .push(
                TextInput::new(
                    tr("languages.search", "Search by name…"),
                    &self.packs.filter,
                )
                .on_input(Message::LanguageFilterChanged)
                .style(theme::input)
                .size(13),
            );

        let mut shown = 0;
        for region in REGIONS {
            let rows: Vec<&Language> = self
                .catalog
                .iter()
                .filter(|l| l.region == region && matches(l))
                .collect();
            if rows.is_empty() {
                continue;
            }
            col = col.push(
                Text::new(region_label(region))
                    .size(12)
                    .font(font_bold())
                    .color(b.muted),
            );
            for lang in rows {
                shown += 1;
                col = col.push(self.catalog_row(lang));
            }
        }
        if shown == 0 {
            col = col.push(
                Text::new(tr("languages.no_match", "No language matches that."))
                    .size(13)
                    .color(b.muted),
            );
        }
        col = col.push(tip(
            b,
            tr(
                "languages.add_keyboard",
                "To type in a language that is not in your keyboards above, add \
                 its keyboard in your system settings, then reopen this window.",
            ),
        ));
        card(col)
    }

    fn catalog_row<'a>(&'a self, lang: &'a Language) -> Element<'a, Message> {
        let b = self.brand();
        let mut name = Row::new()
            .spacing(8)
            .align_y(Alignment::Center)
            .push(Text::new(lang.name.clone()).size(13).color(b.ink));
        if lang.name != lang.english {
            name = name.push(Text::new(lang.english.clone()).size(12).color(b.muted));
        }
        Column::new()
            .spacing(3)
            .push(name)
            .push(self.status_row(lang, true))
            .into()
    }

    // ── One language's dictionary ───────────────────────────────────────

    fn language_of(&self, id: &str) -> Option<&Language> {
        self.catalog.iter().find(|l| l.id == id)
    }

    fn state_of(&self, lang: &Language) -> DictionaryState {
        self.dict_states
            .get(&lang.stem)
            .copied()
            .unwrap_or(DictionaryState::LayoutOnly)
    }

    /// "Ready · Remove", "Needs a dictionary (≈ 12 MB) · Download",
    /// a progress bar, or an honest "no dictionary exists".
    fn status_row<'a>(&'a self, lang: &'a Language, compact: bool) -> Element<'a, Message> {
        let b = self.brand();
        let state = self.state_of(lang);
        let job = self.packs.jobs.get(&lang.dictionary);

        if let Some(job) = job {
            return self.job_row(lang, job);
        }

        let size = match &self.packs.index {
            PackIndex::Ready(m) => m
                .packs
                .get(&lang.dictionary)
                .map(|p| megabytes(poltertype_update::pack_download_size(p))),
            _ => None,
        };

        let (text, color, offer) = match state {
            DictionaryState::Bundled => (
                tr("languages.state_ready", "Dictionary installed").to_owned(),
                b.ecto,
                Offer::None,
            ),
            DictionaryState::Installed => (
                tr("languages.state_downloaded", "Dictionary downloaded").to_owned(),
                b.ecto,
                Offer::Remove { stem: lang.dictionary.clone() },
            ),
            // In the long list a dozen of these is not an alarm: say what is
            // so, in the muted colour, and put the size on the button.
            DictionaryState::Available if compact => (
                tr("languages.state_not_installed", "Dictionary not installed").to_owned(),
                b.muted,
                Offer::Download { stem: lang.dictionary.clone(), mb: size },
            ),
            DictionaryState::Available => (
                match size {
                    Some(mb) => tr_args(
                        "languages.state_available_mb",
                        "No dictionary yet · {} MB to download",
                        &[&mb.to_string()],
                    ),
                    None => tr("languages.state_available", "No dictionary yet · available to download")
                        .to_owned(),
                },
                b.warn,
                Offer::Download { stem: lang.dictionary.clone(), mb: None },
            ),
            DictionaryState::LayoutOnly => (
                tr(
                    "languages.state_layout_only",
                    "Keyboard layout only · no dictionary exists yet, words are judged by their letters",
                )
                .to_owned(),
                b.muted,
                Offer::None,
            ),
        };

        let mut row = Row::new()
            .spacing(12)
            .align_y(Alignment::Center)
            .push(Text::new(text).size(12).color(color))
            .push(Space::new().width(Length::Fill));
        row = match offer {
            Offer::None => row,
            Offer::Download { stem, mb } => row.push(action(
                match mb {
                    Some(mb) => tr_args(
                        "languages.download_mb",
                        "Download · {} MB",
                        &[&mb.to_string()],
                    ),
                    None => tr("languages.download", "Download").to_owned(),
                },
                Some(Message::PackDownload(stem)),
            )),
            Offer::Remove { stem } => row.push(action(
                tr("languages.remove", "Remove"),
                Some(Message::PackRemove(stem)),
            )),
        };
        row.into()
    }

    fn job_row<'a>(&'a self, lang: &'a Language, job: &'a PackJob) -> Element<'a, Message> {
        let b = self.brand();
        if let Some(error) = &job.error {
            return button_run(vec![
                Text::new(tr_args(
                    "languages.failed",
                    "Could not download: {}",
                    &[error.as_str()],
                ))
                .size(12)
                .color(b.garble)
                .into(),
                action(
                    tr("languages.retry", "Try again"),
                    Some(Message::PackDownload(lang.dictionary.clone())),
                )
                .into(),
            ]);
        }
        let (label, fraction) = if job.running && job.total > 0 {
            (
                tr_args(
                    "languages.downloading",
                    "Downloading… {} of {} MB",
                    &[
                        &format!("{:.1}", job.done as f64 / 1_048_576.0),
                        &format!("{:.1}", job.total as f64 / 1_048_576.0),
                    ],
                ),
                (job.done as f32 / job.total as f32).clamp(0.0, 1.0),
            )
        } else {
            (
                tr("languages.contacting", "Contacting GitHub…").to_owned(),
                0.0,
            )
        };
        Row::new()
            .spacing(12)
            .align_y(Alignment::Center)
            .push(Text::new(label).size(12).color(b.brand))
            .push(
                iced::widget::progress_bar(0.0..=1.0, fraction)
                    .girth(6)
                    .length(Length::Fixed(160.0)),
            )
            .into()
    }
}

fn region_label(region: Region) -> &'static str {
    match region {
        Region::Europe => tr("languages.region_europe", "Europe"),
        Region::Americas => tr("languages.region_americas", "Americas"),
        Region::Africa => tr("languages.region_africa", "Africa"),
        Region::Asia => tr("languages.region_asia", "Asia and the Middle East"),
    }
}
