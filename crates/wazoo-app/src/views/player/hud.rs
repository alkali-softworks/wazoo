/*!
 * ALKALI SOFTWORKS - Wazoo
 *
 * Video Player Controls HUD & Overlays
 */

use crate::app::{
    PLAYER_CONTROLS_BOTTOM_PORTION, PLAYER_CONTROLS_MAX_WIDTH, PLAYER_CONTROLS_TOP_PORTION,
    WazooApp,
};
use crate::assets::{
    SVG_PLAYER_COPY, SVG_PLAYER_FLIP, SVG_PLAYER_MUTE, SVG_PLAYER_NEXT, SVG_PLAYER_PAUSE,
    SVG_PLAYER_PLAY, SVG_PLAYER_PREV, SVG_PLAYER_REPEAT, SVG_PLAYER_SHUFFLE, SVG_PLAYER_TRANSCRIPT,
    SVG_PLAYER_VOLUME,
};
use crate::cursor;
use crate::format;
use crate::message::Message;
use crate::state::AppPlayer;
use crate::theme;
use iced::{
    Alignment, Element, Length, Theme,
    widget::{Space, Stack, button, column, container, row, slider, svg, text},
};
use wazoo_core::PlaybackMode;

enum TitlePillBadge {
    Static(String),
    Genre(String),
}

impl WazooApp {
    pub fn view_title_pill<'a>(&self, path: &str, alpha: f32) -> Element<'a, Message> {
        let pal = self.theme_palette;
        let meta = self.get_metadata_for_path(path);
        let (primary, secondary, badges) = if let Some(m) = meta {
            let p = if let Some(ref st) = m.series_title {
                format::clean_metadata_title(st)
            } else {
                format::clean_metadata_title(&m.title)
            };

            let s = if let (Some(sn), Some(en)) = (m.season_number, m.episode_number) {
                Some(format!(
                    "S{:02}E{:02} - {}",
                    sn,
                    en,
                    format::clean_metadata_title(&m.title)
                ))
            } else if let Some(ref tag) = m.tagline {
                Some(tag.clone())
            } else {
                let (_, raw_sec) = format::format_title_lines(path);
                raw_sec
            };

            let mut b = Vec::new();
            if let Some(y) = m.year {
                b.push(TitlePillBadge::Static(y.to_string()));
            }
            if let Some(ref cr) = m.content_rating {
                if !cr.is_empty() {
                    b.push(TitlePillBadge::Static(cr.clone()));
                }
            }
            for g in m
                .genres
                .iter()
                .map(|g| g.trim())
                .filter(|g| !g.is_empty())
                .take(2)
            {
                b.push(TitlePillBadge::Genre(g.to_string()));
            }
            if let Some(r) = m.rating {
                b.push(TitlePillBadge::Static(format!("★ {:.1}", r)));
            }

            (p, s, b)
        } else {
            let (p, s) = format::format_title_lines(path);
            (p, s, Vec::new())
        };

        let mut title_col = column![
            text(primary.clone())
                .size(18)
                .font(iced::Font {
                    weight: iced::font::Weight::Bold,
                    ..Default::default()
                })
                .color(theme::with_alpha(pal.hud_text, alpha))
        ]
        .spacing(4);

        if let Some(sub) = secondary {
            title_col = title_col.push(
                text(sub)
                    .size(15)
                    .font(iced::Font {
                        weight: iced::font::Weight::Semibold,
                        ..Default::default()
                    })
                    .color(theme::with_alpha(pal.hud_text, 0.88 * alpha)),
            );
        }

        if !badges.is_empty() {
            let badge_text = |label: String| {
                text(label)
                    .size(10)
                    .font(iced::Font {
                        weight: iced::font::Weight::Medium,
                        ..Default::default()
                    })
                    .color(theme::with_alpha(pal.hud_text, alpha))
            };
            let mut badge_row = row![].spacing(6).align_y(Alignment::Center);
            for b in badges {
                let badge_el: Element<'a, Message> = match b {
                    TitlePillBadge::Static(label) => container(badge_text(label))
                        .padding([2, 6])
                        .style(move |_| container::Style {
                            background: Some(iced::Background::Color(theme::with_alpha(
                                pal.hud_text,
                                0.12 * alpha,
                            ))),
                            border: iced::Border {
                                radius: pal.radius(4.0).into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        })
                        .into(),
                    TitlePillBadge::Genre(genre) => button(badge_text(genre.clone()))
                        .padding([2, 6])
                        .style(theme::title_pill_genre_button_style_with_alpha(pal, alpha))
                        .on_press(Message::SetActiveQuery(genre))
                        .into(),
                };
                badge_row = badge_row.push(badge_el);
            }
            title_col = title_col.push(badge_row);
        }

        let content: Element<'a, Message> = title_col.into();

        let query = primary.trim().to_string();
        let mut pill_btn = button(content)
            .padding(iced::Padding {
                top: 10.0,
                right: 20.0,
                bottom: 10.0,
                left: 16.0,
            })
            .style(theme::title_pill_button_style_with_alpha(pal, alpha));

        if !query.is_empty() {
            pill_btn = pill_btn.on_press(Message::SetActiveQuery(query));
        }

        cursor::PointerCursor::new(container(pill_btn).max_width(700.0)).into()
    }

    pub(crate) fn view_loading_spinner<'a>(&self) -> Element<'a, Message> {
        let pal = self.theme_palette;
        let angle = self.overlay.spinner_angle() as u32;
        let accent_hex = pal.accent_hex();
        let spinner_svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 36 36" fill="none">
<circle cx="18" cy="18" r="14" stroke="rgba(255,255,255,0.15)" stroke-width="3"/>
<path d="M18 4 A14 14 0 0 1 32 18" stroke="{}" stroke-width="3" stroke-linecap="round" transform="rotate({} 18 18)"/>
</svg>"##,
            accent_hex, angle
        );

        let loading_card = container(
            column![
                svg(svg::Handle::from_memory(spinner_svg.into_bytes()))
                    .width(Length::Fixed(40.0))
                    .height(Length::Fixed(40.0)),
                text(self.t("common.loading"))
                    .size(13)
                    .color(pal.hud_text),
            ]
            .spacing(12)
            .align_x(Alignment::Center),
        )
        .padding([16, 24])
        .style(move |_theme: &Theme| container::Style {
            background: Some(iced::Background::Color(theme::with_alpha(
                pal.hud_bg,
                pal.hud_opacity,
            ))),
            border: iced::Border {
                radius: pal.radius(12.0).into(),
                width: 1.0,
                color: theme::with_alpha(pal.primary, 0.4),
            },
            shadow: iced::Shadow {
                color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.5),
                offset: iced::Vector::new(0.0, 4.0),
                blur_radius: 16.0,
            },
            ..Default::default()
        });

        container(loading_card)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    pub(crate) fn view_player_hud<'a>(
        &self,
        p: &'a AppPlayer,
        is_focused: bool,
        is_loading: bool,
        overlay_alpha: f32,
        video_x: f32,
        video_y: f32,
    ) -> Element<'a, Message> {
        let pal = self.theme_palette;
        let player_id = p.id;
        let pos = p.position();
        let dur = p.duration();
        let loop_str = self.t("common.loop");
        let start_str = self.t("common.start");
        let end_str = self.t("common.end");
        let loop_indicator = match (p.mark_in(), p.mark_out()) {
            (Some(i), Some(o)) => format!(
                " - {} {} ➔ {}",
                loop_str,
                format::format_time_str(i.as_secs_f64()),
                format::format_time_str(o.as_secs_f64())
            ),
            (Some(i), None) => {
                format!(
                    " - {} {} ➔ {}",
                    loop_str,
                    format::format_time_str(i.as_secs_f64()),
                    end_str
                )
            }
            (None, Some(o)) => format!(
                " - {} {} ➔ {}",
                loop_str,
                start_str,
                format::format_time_str(o.as_secs_f64())
            ),
            (None, None) => String::new(),
        };
        let time_str = format!(
            "{} / {}{}",
            format::format_time_str(pos.as_secs_f64()),
            format::format_time_str(dur.as_secs_f64()),
            loop_indicator
        );

        let progress_ratio = if dur.as_secs_f64() > 0.0 {
            (pos.as_secs_f64() / dur.as_secs_f64()).clamp(0.0, 1.0) as f32
        } else {
            0.0f32
        };

        let is_audio_menu_open = self.open_audio_menu_id == Some(player_id);

        let title_pill = self.view_title_pill(&p.state.path, overlay_alpha);
        let top_row = if video_x > 0.0 {
            row![
                Space::new().width(Length::Fixed(video_x)),
                title_pill,
                Space::new().width(Length::Fill),
            ]
        } else {
            row![title_pill, Space::new().width(Length::Fill)]
        }
        .width(Length::Fill);

        let seek_slider = slider(0.0..=1.0, progress_ratio, move |ratio| {
            Message::SeekRatio(player_id, ratio)
        })
        .step(0.001_f32)
        .height(24.0)
        .style(theme::progress_slider_style_with_alpha(pal, overlay_alpha))
        .width(Length::Fill);

        let time_display = theme::diffuse_shadowed_text(time_str, 14, overlay_alpha);

        let progress_bar_with_timestamp = cursor::PointerCursor::new(
            Stack::new().push(seek_slider).push(
                container(time_display)
                    .width(Length::Fill)
                    .height(Length::Fixed(24.0))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            ),
        );

        let hud_icon_col = theme::with_alpha(pal.hud_text, overlay_alpha);
        let play_pause_icon = if p.state.is_playing {
            svg(svg::Handle::from_memory(SVG_PLAYER_PAUSE))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .style(move |_, _| svg::Style {
                    color: Some(hud_icon_col),
                })
        } else {
            svg(svg::Handle::from_memory(SVG_PLAYER_PLAY))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .style(move |_, _| svg::Style {
                    color: Some(hud_icon_col),
                })
        };

        let volume_icon = if p.state.is_muted {
            svg(svg::Handle::from_memory(SVG_PLAYER_MUTE))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .style(move |_, _| svg::Style {
                    color: Some(hud_icon_col),
                })
        } else {
            svg(svg::Handle::from_memory(SVG_PLAYER_VOLUME))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .style(move |_, _| svg::Style {
                    color: Some(hud_icon_col),
                })
        };

        let is_shuffle = p.shuffle;
        let play_mode_icon = if is_shuffle {
            svg(svg::Handle::from_memory(SVG_PLAYER_SHUFFLE))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .style(move |_, _| svg::Style {
                    color: Some(hud_icon_col),
                })
        } else {
            svg(svg::Handle::from_memory(SVG_PLAYER_REPEAT))
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .style(move |_, _| svg::Style {
                    color: Some(hud_icon_col),
                })
        };

        let prev_icon = svg(svg::Handle::from_memory(SVG_PLAYER_PREV))
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .style(move |_, _| svg::Style {
                color: Some(hud_icon_col),
            });

        let next_icon = svg(svg::Handle::from_memory(SVG_PLAYER_NEXT))
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .style(move |_, _| svg::Style {
                color: Some(hud_icon_col),
            });

        let copy_icon = svg(svg::Handle::from_memory(SVG_PLAYER_COPY))
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .style(move |_, _| svg::Style {
                color: Some(hud_icon_col),
            });

        let is_transcript_open = self.drawers.show_transcript && is_focused;
        let transcript_icon_col = if is_transcript_open {
            theme::with_alpha(pal.primary, overlay_alpha)
        } else {
            theme::with_alpha(pal.hud_text, 0.55 * overlay_alpha)
        };
        let transcript_icon = svg(svg::Handle::from_memory(SVG_PLAYER_TRANSCRIPT))
            .width(Length::Fixed(20.0))
            .height(Length::Fixed(20.0))
            .style(move |_, _| svg::Style {
                color: Some(transcript_icon_col),
            });

        let mut controls_row = row![
            button(
                container(text("CC").size(13).font(iced::Font {
                    weight: iced::font::Weight::Bold,
                    ..Default::default()
                }))
                .center_x(Length::Shrink)
                .center_y(Length::Shrink),
            )
            .style(theme::cc_button_style_with_alpha(
                pal,
                self.subtitles_enabled,
                overlay_alpha
            ))
            .on_press(Message::ToggleSubtitles)
            .padding([4, 8]),
            button(transcript_icon)
                .style(theme::transcript_button_style_with_alpha(
                    pal,
                    is_transcript_open,
                    overlay_alpha
                ))
                .on_press(Message::ToggleTranscriptForPlayer(player_id))
                .padding([4, 6]),
            button(volume_icon)
                .style(theme::player_control_button_style_with_alpha(
                    pal,
                    overlay_alpha
                ))
                .on_press(Message::TogglePlayerMute(player_id))
                .padding([4, 6]),
            cursor::PointerCursor::new(
                slider(0.0..=1.0, p.state.volume as f32, move |v| {
                    Message::SetVolume(player_id, v as f64)
                },)
                .step(0.01_f32)
                .style(theme::volume_slider_style_with_alpha(pal, overlay_alpha))
                .width(Length::Fixed(80.0)),
            ),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        if p.state.audio_tracks.len() > 1 {
            let active_label = p
                .state
                .current_audio_track_id
                .and_then(|cid| p.state.audio_tracks.iter().find(|t| t.id == cid))
                .map(|t| wazoo_media::format_audio_track_label(t, 0))
                .or_else(|| {
                    p.state
                        .audio_tracks
                        .first()
                        .map(|t| wazoo_media::format_audio_track_label(t, 0))
                })
                .unwrap_or_else(|| "Audio".to_string());

            let arrow = if is_audio_menu_open { "▴" } else { "▾" };

            let audio_button = button(
                container(text(format!("{active_label} {arrow}")).size(12))
                    .center_x(Length::Shrink)
                    .center_y(Length::Shrink),
            )
            .style(theme::audio_track_button_style_with_alpha(
                pal,
                is_audio_menu_open,
                overlay_alpha,
            ))
            .on_press(Message::ToggleAudioMenu(player_id))
            .padding([4, 10]);

            controls_row = controls_row.push(cursor::PointerCursor::new(audio_button));
        }

        let mut controls_row = controls_row.push(Space::new().width(Length::Fill));

        if self.settings.playback_mode == PlaybackMode::Flip {
            let flip_col = theme::with_alpha(pal.primary, overlay_alpha);
            let flip_icon = svg(svg::Handle::from_memory(SVG_PLAYER_FLIP))
                .width(Length::Fixed(18.0))
                .height(Length::Fixed(18.0))
                .style(move |_, _| svg::Style {
                    color: Some(flip_col),
                });

            let flip_content = row![
                flip_icon,
                text(format!("{}s", p.flip.countdown))
                    .size(12)
                    .font(iced::Font {
                        weight: iced::font::Weight::Bold,
                        ..Default::default()
                    }),
            ]
            .spacing(4)
            .align_y(Alignment::Center);

            controls_row = controls_row.push(cursor::PointerCursor::new(
                button(flip_content)
                    .style(theme::player_control_button_style_with_alpha(
                        pal,
                        overlay_alpha
                    ))
                    .on_press(Message::ToggleFlipMode)
                    .padding([4, 8]),
            ));
        }

        let mut controls_row = controls_row;
        if p.has_loop() {
            let loop_badge_text = match (p.mark_in(), p.mark_out()) {
                (Some(i), Some(o)) => format!(
                    "🔁 {} - {}",
                    format::format_time_str(i.as_secs_f64()),
                    format::format_time_str(o.as_secs_f64())
                ),
                (Some(i), None) => {
                    format!("🔁 In: {}", format::format_time_str(i.as_secs_f64()))
                }
                (None, Some(o)) => {
                    format!("🔁 Out: {}", format::format_time_str(o.as_secs_f64()))
                }
                (None, None) => "🔁".to_string(),
            };
            controls_row = controls_row.push(cursor::PointerCursor::new(
                button(
                    container(
                        row![
                            text(loop_badge_text).size(12).font(iced::Font {
                                weight: iced::font::Weight::Bold,
                                ..Default::default()
                            }),
                            text(" ✕")
                                .size(11)
                                .color(iced::Color::from_rgb(0.95, 0.4, 0.4)),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .center_x(Length::Shrink)
                    .center_y(Length::Shrink),
                )
                .style(theme::audio_track_button_style_with_alpha(
                    pal,
                    true,
                    overlay_alpha,
                ))
                .on_press(Message::ClearLoop(player_id))
                .padding([4, 8]),
            ));
        }

        let controls_row = controls_row
            .push(
                button(copy_icon)
                    .style(theme::player_control_button_style_with_alpha(
                        pal,
                        overlay_alpha
                    ))
                    .on_press(Message::CopyPlayerInfo(player_id))
                    .padding([4, 8]),
            )
            .push(
                button(play_mode_icon)
                    .style(theme::player_control_button_style_with_alpha(
                        pal,
                        overlay_alpha
                    ))
                    .on_press(Message::TogglePlayerShuffle(player_id))
                    .padding([4, 8]),
            )
            .push(
                button(prev_icon)
                    .style(theme::player_control_button_style_with_alpha(
                        pal,
                        overlay_alpha
                    ))
                    .on_press(Message::PrevVideo(player_id))
                    .padding([4, 8]),
            )
            .push(
                button(play_pause_icon)
                    .style(theme::player_control_button_style_with_alpha(
                        pal,
                        overlay_alpha
                    ))
                    .on_press(Message::TogglePlay(player_id))
                    .padding([4, 8]),
            )
            .push(
                button(next_icon)
                    .style(theme::player_control_button_style_with_alpha(
                        pal,
                        overlay_alpha
                    ))
                    .on_press(Message::NextVideo(player_id))
                    .padding([4, 8]),
            );

        let mut bottom_col = column![];

        if is_audio_menu_open && p.state.audio_tracks.len() > 1 {
            let track_labels: Vec<(i64, String)> = p
                .state
                .audio_tracks
                .iter()
                .enumerate()
                .map(|(i, t)| (t.id, wazoo_media::format_audio_track_label(t, i)))
                .collect();

            let max_chars = track_labels
                .iter()
                .map(|(_, label)| label.chars().count())
                .max()
                .unwrap_or(0);

            let card_width = ((max_chars as f32) * 7.5 + 60.0).clamp(150.0, 500.0);

            let menu_items: Vec<Element<'a, Message>> = track_labels
                .into_iter()
                .map(|(track_id, label)| {
                    let is_selected = Some(track_id) == p.state.current_audio_track_id;
                    let selected_fg = theme::readable_hud_accent_on(
                        pal,
                        theme::mix_color(pal.hud_bg, pal.primary, 0.20),
                    );
                    let item_row = row![
                        text(if is_selected { "✓" } else { "" })
                            .size(13)
                            .color(if is_selected {
                                selected_fg
                            } else {
                                iced::Color::TRANSPARENT
                            })
                            .width(Length::Fixed(14.0)),
                        text(label).size(12).color(if is_selected {
                            selected_fg
                        } else {
                            pal.hud_text
                        }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center);

                    let item_btn = button(item_row)
                        .style(theme::audio_menu_item_style(pal, is_selected))
                        .on_press(Message::SelectAudioTrack(player_id, track_id))
                        .padding([6, 10])
                        .width(Length::Fill);

                    cursor::PointerCursor::new(item_btn).into()
                })
                .collect();

            let audio_menu_card = container(
                column(menu_items)
                    .spacing(2)
                    .width(Length::Fixed(card_width)),
            )
            .padding(4)
            .style(theme::audio_menu_card_style(pal));

            let menu_row = row![
                Space::new().width(Length::Fixed(230.0)),
                audio_menu_card,
                Space::new().width(Length::Fill),
            ];
            bottom_col = bottom_col.push(menu_row);
        }

        bottom_col = bottom_col
            .push(controls_row)
            .push(progress_bar_with_timestamp)
            .spacing(8);

        let controls_overlay = container(bottom_col)
            .padding(iced::Padding {
                top: 10.0,
                right: 18.0,
                bottom: 12.0,
                left: 18.0,
            })
            .max_width(PLAYER_CONTROLS_MAX_WIDTH)
            .width(Length::Fill)
            .style(theme::controls_overlay_style_with_alpha(pal, overlay_alpha));

        let centered_overlay = container(controls_overlay)
            .width(Length::Fill)
            .center_x(Length::Fill);

        let top_space = 80.0 + video_y;

        let overlays_column = if is_loading {
            column![
                Space::new().height(Length::Fixed(top_space)),
                top_row,
                Space::new().height(Length::Fill),
            ]
        } else {
            column![
                Space::new().height(Length::Fixed(top_space)),
                top_row,
                Space::new().height(Length::FillPortion(PLAYER_CONTROLS_TOP_PORTION)),
                centered_overlay,
                Space::new().height(Length::FillPortion(PLAYER_CONTROLS_BOTTOM_PORTION)),
            ]
        }
        .width(Length::Fill)
        .height(Length::Fill);

        overlays_column.into()
    }
}
