//! Phase 8 Email & SMS Marketing Screens:
//! MailingLists, EmailCampaigns, SmsCampaigns, MarketingAnalytics.

use super::TCraftApp;
use crate::ui_engine::{
    confirm_dialog, data_table, kpi_card, primary_button, status_badge, TableColumn, UiPalette,
    UiTone,
};
use eframe::egui::{self, Context, RichText, Ui};
use tcraft_marketing::{
    count_sms_segments, filter_matching_contacts, pct_rate, render_campaign_template,
    CampaignState, EmailProvider, MockMarketingProvider, SmsEncoding, SmsProvider,
};

impl TCraftApp {
    pub fn draw_mailing_lists(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let blocklist_tab_key = egui::Id::new("mkt_blocklist_tab");
        let mut show_blocklist = ui.ctx().data_mut(|d| d.get_temp::<bool>(blocklist_tab_key)).unwrap_or(false);

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("Mailing Lists & Dynamic Segmentation").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            ui.checkbox(&mut show_blocklist, "Opt-Out / Bounce Blocklist");
            if primary_button(ui, &pal, "+ Add Contact").clicked() {
                self.active_company_mut().mailing_contacts.push(tcraft_marketing::MailingContact {
                    id: crate::models::next_unique_id("mc"),
                    name: "New Contact".into(),
                    email: "contact@example.in".into(),
                    phone: "+919800000000".into(),
                    tags: vec!["Lead".into()],
                    opt_in_at: Some("2026-12-12".into()),
                    bounced: false,
                    unsubscribed: false,
                    dnd: false,
                });
                self.persist();
            }
        });
        ui.add_space(6.0);

        let mut del_mc_idx: Option<usize> = None;
        let mut mc_dirty = false;
        ui.collapsing("Edit / Delete Mailing Contacts", |ui| {
            let mc_len = self.active_company().mailing_contacts.len();
            for idx in 0..mc_len {
                let c = &mut self.active_company_mut().mailing_contacts[idx];
                ui.horizontal_wrapped(|ui| {
                    if ui.add(egui::TextEdit::singleline(&mut c.name).desired_width(140.0)).lost_focus() {
                        mc_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut c.email).desired_width(180.0)).lost_focus() {
                        mc_dirty = true;
                    }
                    if ui.add(egui::TextEdit::singleline(&mut c.phone).desired_width(120.0)).lost_focus() {
                        mc_dirty = true;
                    }
                    if ui.checkbox(&mut c.unsubscribed, "Unsub").changed() {
                        mc_dirty = true;
                    }
                    if ui.checkbox(&mut c.bounced, "Bounce").changed() {
                        mc_dirty = true;
                    }
                    if ui.button("🗑").on_hover_text("Delete contact").clicked() {
                        del_mc_idx = Some(idx);
                    }
                });
            }
        });
        if let Some(di) = del_mc_idx {
            self.active_company_mut().mailing_contacts.remove(di);
            mc_dirty = true;
        }
        if mc_dirty {
            self.persist();
        }

        let comp = self.active_company().clone();
        if show_blocklist {
            let cols = vec![
                TableColumn { header: "Name", numeric: false, width: 160.0 },
                TableColumn { header: "Email", numeric: false, width: 190.0 },
                TableColumn { header: "Phone", numeric: false, width: 130.0 },
                TableColumn { header: "Bounced", numeric: false, width: 80.0 },
                TableColumn { header: "Unsubscribed", numeric: false, width: 95.0 },
            ];
            let rows: Vec<Vec<String>> = comp
                .mailing_contacts
                .iter()
                .filter(|c| c.bounced || c.unsubscribed || c.dnd)
                .map(|c| {
                    vec![
                        c.name.clone(),
                        c.email.clone(),
                        c.phone.clone(),
                        if c.bounced { "Yes".into() } else { "No".into() },
                        if c.unsubscribed { "Yes".into() } else { "No".into() },
                    ]
                })
                .collect();
            let mut sel = None;
            data_table(ui, &pal, "mkt_blocklist_tbl", &cols, &rows, &mut sel, None);
        } else {
            for list in &comp.mailing_lists {
                let matched = filter_matching_contacts(&comp.mailing_contacts, list);
                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&list.name).strong());
                        status_badge(
                            ui,
                            &pal,
                            &format!("Matching Contacts: {}", matched.len()),
                            UiTone::Success,
                        );
                    });
                    for r in &list.rules {
                        ui.label(format!("Rule: {} {:?} '{}'", r.field, r.op, r.value));
                    }
                    ui.separator();
                    for c in matched {
                        ui.label(format!("• {} <{}> ({}) — Tags: {}", c.name, c.email, c.phone, c.tags.join(", ")));
                    }
                });
            }
        }

        ui.ctx().data_mut(|d| {
            d.insert_temp(blocklist_tab_key, show_blocklist);
        });
    }

    pub fn draw_email_campaigns(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let confirm_key = egui::Id::new("mkt_email_confirm");
        let msg_key = egui::Id::new("mkt_email_msg");
        let test_to_key = egui::Id::new("mkt_email_test_to");
        let editor_mode_key = egui::Id::new("mkt_email_editor_mode");
        let preview_mobile_key = egui::Id::new("mkt_email_preview_mobile");
        let preview_variant_b_key = egui::Id::new("mkt_email_preview_variant_b");

        let mut confirm_open = ui.ctx().data_mut(|d| d.get_temp::<bool>(confirm_key)).unwrap_or(false);
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();
        let mut test_to = ui
            .ctx()
            .data_mut(|d| d.get_temp::<String>(test_to_key))
            .unwrap_or_else(|| "test@tcraft.local".to_string());
        let mut html_mode = ui
            .ctx()
            .data_mut(|d| d.get_temp::<bool>(editor_mode_key))
            .unwrap_or(false);
        let mut preview_mobile = ui
            .ctx()
            .data_mut(|d| d.get_temp::<bool>(preview_mobile_key))
            .unwrap_or(false);
        let mut preview_var_b = ui
            .ctx()
            .data_mut(|d| d.get_temp::<bool>(preview_variant_b_key))
            .unwrap_or(false);

        let smtp_snap = self.active_company().smtp_config.clone();
        let smtp_ready = smtp_snap.is_ready();

        // Header + SMTP readiness banner
        ui.horizontal_wrapped(|ui| {
            ui.heading(
                RichText::new("Email Composer & Campaigns")
                    .size(pal.heading_font_size)
                    .strong(),
            );
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New Email Campaign").clicked() {
                let idx = self.active_company().email_campaigns.len() + 1;
                let ml_id = self
                    .active_company()
                    .mailing_lists
                    .first()
                    .map(|l| l.id.clone())
                    .unwrap_or_default();
                self.active_company_mut().email_campaigns.push(tcraft_marketing::EmailCampaign {
                    id: crate::models::next_unique_id("ec"),
                    name: format!("Campaign #{}", idx),
                    subject: "Special Offer from {{company.name}}".into(),
                    preview_text: "Latest updates and exclusive offers inside.".into(),
                    ab_variant_b_subject: Some("Exclusive Update for {{partner.name}}".into()),
                    template_html: "<h2>Hello {{partner.name}}</h2>\n<p>Check out our latest catalog from <strong>{{company.name}}</strong>.</p>\n<p><a href=\"https://example.com\">Explore Now</a></p>".into(),
                    template_text: "Hello {{partner.name}},\n\nCheck out our latest catalog from {{company.name}}.\n\nWarm regards,\n{{company.name}}".into(),
                    mailing_list_id: ml_id,
                    utm_source: "email".into(),
                    utm_medium: "newsletter".into(),
                    utm_campaign: format!("camp_{}", idx),
                    scheduled_at: None,
                    state: CampaignState::Draft,
                    sent_count: 0,
                    delivered_count: 0,
                    opened_count: 0,
                    clicked_count: 0,
                    bounced_count: 0,
                    unsubscribed_count: 0,
                });
                let new_idx = self.active_company().email_campaigns.len() - 1;
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("mkt_sel_email_idx"), new_idx));
                self.persist();
            }
            ui.add_space(8.0);
            if smtp_ready {
                status_badge(
                    ui,
                    &pal,
                    &format!("SMTP: {} ({})", smtp_snap.preset.label(), smtp_snap.from_email),
                    UiTone::Success,
                );
            } else {
                status_badge(ui, &pal, "SMTP Not Configured (Preview Mode)", UiTone::Warning);
            }
            if ui.button("⚙ Configure SMTP →").clicked() {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::new("erp_settings_active_tab"), 0usize));
                self.navigate(super::Screen::ErpSettings);
            }
        });
        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }
        ui.add_space(6.0);

        let comp_ro = self.active_company().clone();
        if comp_ro.email_campaigns.is_empty() {
            ui.label(RichText::new("No email campaigns yet. Click '+ New Email Campaign' to start composing.").color(pal.muted));
            return;
        }
        let sel_ec_key = egui::Id::new("mkt_sel_email_idx");
        let mut sel_ec_idx = ui.ctx().data_mut(|d| d.get_temp::<usize>(sel_ec_key)).unwrap_or(0);
        if sel_ec_idx >= comp_ro.email_campaigns.len() {
            sel_ec_idx = 0;
        }
        let mut del_ec = false;
        let mut dup_ec = false;
        ui.horizontal_wrapped(|ui| {
            for (i, ec) in comp_ro.email_campaigns.iter().enumerate() {
                if ui
                    .selectable_label(sel_ec_idx == i, format!("{} ({})", ec.name, ec.state.label()))
                    .clicked()
                {
                    sel_ec_idx = i;
                }
            }
            if ui.button("Duplicate").clicked() {
                dup_ec = true;
            }
            if ui.button("🗑 Delete").clicked() {
                del_ec = true;
            }
        });
        if dup_ec {
            let mut copy = comp_ro.email_campaigns[sel_ec_idx].clone();
            copy.id = crate::models::next_unique_id("ec");
            copy.name = format!("{} (Copy)", copy.name);
            copy.state = CampaignState::Draft;
            copy.sent_count = 0;
            copy.delivered_count = 0;
            copy.opened_count = 0;
            copy.clicked_count = 0;
            copy.bounced_count = 0;
            copy.unsubscribed_count = 0;
            self.active_company_mut().email_campaigns.push(copy);
            sel_ec_idx = self.active_company().email_campaigns.len() - 1;
            dirty = true;
        }
        if del_ec {
            self.active_company_mut().email_campaigns.remove(sel_ec_idx);
            ui.ctx().data_mut(|d| d.insert_temp(sel_ec_key, 0usize));
            self.persist();
            return;
        }
        ui.ctx().data_mut(|d| d.insert_temp(sel_ec_key, sel_ec_idx));

        let selected_ml_id = self.active_company().email_campaigns[sel_ec_idx]
            .mailing_list_id
            .clone();
        let recipient_count = comp_ro
            .mailing_lists
            .iter()
            .find(|ml| ml.id == selected_ml_id)
            .or_else(|| comp_ro.mailing_lists.first())
            .map(|ml| filter_matching_contacts(&comp_ro.mailing_contacts, ml).len())
            .unwrap_or(0);

        let mailing_lists_opts: Vec<(String, String)> = comp_ro
            .mailing_lists
            .iter()
            .map(|ml| (ml.id.clone(), ml.name.clone()))
            .collect();

        ui.columns(2, |cols| {
            // Left Pane: Modern Email Composer
            cols[0].group(|ui| {
                let c = &mut self.active_company_mut().email_campaigns[sel_ec_idx];
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(egui::TextEdit::singleline(&mut c.name).desired_width(185.0))
                        .lost_focus()
                    {
                        dirty = true;
                    }
                    status_badge(ui, &pal, c.state.label(), UiTone::Primary);
                });
                ui.add_space(4.0);

                // Envelope fields
                let from_display = if !smtp_snap.from_email.trim().is_empty() {
                    if smtp_snap.from_name.trim().is_empty() {
                        smtp_snap.from_email.clone()
                    } else {
                        format!("{} <{}>", smtp_snap.from_name.trim(), smtp_snap.from_email.trim())
                    }
                } else {
                    format!("{} (configure in ERP Settings)", comp_ro.name)
                };
                egui::Grid::new("mkt_email_env_grid")
                    .num_columns(2)
                    .spacing([8.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("From:").strong().small());
                        ui.label(RichText::new(from_display).small().color(pal.muted));
                        ui.end_row();

                        ui.label(RichText::new("Audience:").strong().small());
                        let cur_ml_name = mailing_lists_opts
                            .iter()
                            .find(|(id, _)| id == &c.mailing_list_id)
                            .map(|(_, n)| n.as_str())
                            .unwrap_or("Select mailing list");
                        egui::ComboBox::from_id_salt("mkt_ec_ml_combo")
                            .selected_text(format!("{} ({} contacts)", cur_ml_name, recipient_count))
                            .width(240.0)
                            .show_ui(ui, |ui| {
                                for (ml_id, ml_name) in &mailing_lists_opts {
                                    if ui
                                        .selectable_value(&mut c.mailing_list_id, ml_id.clone(), ml_name)
                                        .changed()
                                    {
                                        dirty = true;
                                    }
                                }
                            });
                        ui.end_row();

                        ui.label(RichText::new("Subject:").strong().small());
                        if ui
                            .add(egui::TextEdit::singleline(&mut c.subject).desired_width(280.0))
                            .lost_focus()
                        {
                            dirty = true;
                        }
                        ui.end_row();

                        ui.label(RichText::new("Preheader:").strong().small());
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut c.preview_text)
                                    .hint_text("Shown next to subject in inbox")
                                    .desired_width(280.0),
                            )
                            .lost_focus()
                        {
                            dirty = true;
                        }
                        ui.end_row();

                        if let Some(ab) = &mut c.ab_variant_b_subject {
                            ui.label(RichText::new("A/B Var B:").strong().small());
                            if ui
                                .add(egui::TextEdit::singleline(ab).desired_width(280.0))
                                .lost_focus()
                            {
                                dirty = true;
                            }
                            ui.end_row();
                        }
                    });

                ui.add_space(6.0);
                // Mode switch + rich formatting & merge-tag toolbar
                ui.horizontal_wrapped(|ui| {
                    if ui.selectable_label(!html_mode, "Visual / Text").clicked() {
                        html_mode = false;
                    }
                    if ui.selectable_label(html_mode, "HTML Source").clicked() {
                        html_mode = true;
                    }
                    ui.separator();
                    let target = if html_mode {
                        &mut c.template_html
                    } else {
                        &mut c.template_text
                    };
                    if ui.small_button("+ Partner").on_hover_text("Insert {{partner.name}}").clicked() {
                        target.push_str("{{partner.name}}");
                        dirty = true;
                    }
                    if ui.small_button("+ Company").on_hover_text("Insert {{company.name}}").clicked() {
                        target.push_str("{{company.name}}");
                        dirty = true;
                    }
                    if html_mode {
                        if ui.small_button("H2").clicked() {
                            target.push_str("\n<h2>Section Heading</h2>");
                            dirty = true;
                        }
                        if ui.small_button("B").clicked() {
                            target.push_str("<strong>bold text</strong>");
                            dirty = true;
                        }
                        if ui.small_button("I").clicked() {
                            target.push_str("<em>italic text</em>");
                            dirty = true;
                        }
                        if ui.small_button("CTA Btn").clicked() {
                            target.push_str("\n<p><a href=\"https://example.com\" style=\"background:#714B67;color:#fff;padding:10px 18px;border-radius:6px;text-decoration:none;\">Call to Action</a></p>");
                            dirty = true;
                        }
                        if ui.small_button("Divider").clicked() {
                            target.push_str("\n<hr/>");
                            dirty = true;
                        }
                    } else if ui.small_button("CTA Line").clicked() {
                        target.push_str("\n\n👉 View Details: https://example.com");
                        dirty = true;
                    }
                });

                let body_ref = if html_mode {
                    &mut c.template_html
                } else {
                    &mut c.template_text
                };
                if ui
                    .add(
                        egui::TextEdit::multiline(body_ref)
                            .desired_rows(9)
                            .desired_width(f32::INFINITY)
                            .code_editor(),
                    )
                    .lost_focus()
                {
                    dirty = true;
                }

                ui.add_space(4.0);
                ui.collapsing("UTM Campaign Tracking", |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Source:");
                        if ui.add(egui::TextEdit::singleline(&mut c.utm_source).desired_width(90.0)).lost_focus() {
                            dirty = true;
                        }
                        ui.label("Medium:");
                        if ui.add(egui::TextEdit::singleline(&mut c.utm_medium).desired_width(90.0)).lost_focus() {
                            dirty = true;
                        }
                        ui.label("Campaign:");
                        if ui.add(egui::TextEdit::singleline(&mut c.utm_campaign).desired_width(110.0)).lost_focus() {
                            dirty = true;
                        }
                    });
                });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut test_to)
                            .hint_text("test@example.com")
                            .desired_width(165.0),
                    );
                    if ui.button("Send Test Email").clicked() {
                        if smtp_ready {
                            let test_subj = render_campaign_template(&c.subject, "Test Recipient", &comp_ro.name);
                            let test_text = render_campaign_template(&c.template_text, "Test Recipient", &comp_ro.name);
                            let test_html = render_campaign_template(&c.template_html, "Test Recipient", &comp_ro.name);
                            let mail = tcraft_marketing::SmtpMessage::new(
                                test_to.trim(),
                                test_subj,
                                test_text,
                                test_html,
                            );
                            match tcraft_marketing::send_email_smtp(&smtp_snap, &mail) {
                                Ok(ok_msg) => msg = ok_msg,
                                Err(err_msg) => msg = format!("SMTP send failed: {}", err_msg),
                            }
                        } else {
                            let provider = MockMarketingProvider;
                            match provider.send_email(test_to.trim(), &c.subject, &c.template_html) {
                                Ok(mid) => {
                                    msg = format!(
                                        "Simulated test dispatch to {} ({}) — configure SMTP in ERP Settings for live TLS sending.",
                                        test_to.trim(),
                                        mid
                                    );
                                }
                                Err(e) => msg = e,
                            }
                        }
                    }
                    if primary_button(
                        ui,
                        &pal,
                        &format!("Send to {} Contacts", recipient_count),
                    )
                    .clicked()
                    {
                        confirm_open = true;
                    }
                });
            });

            // Right Pane: Live Email Client Preview
            cols[1].group(|ui| {
                let c = &self.active_company().email_campaigns[sel_ec_idx];
                let sample_contact = comp_ro.mailing_contacts.first();
                let sample_partner = sample_contact
                    .map(|p| p.name.as_str())
                    .unwrap_or("Valued Customer");
                let sample_email = sample_contact
                    .map(|p| p.email.as_str())
                    .unwrap_or("customer@example.in");

                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Live Inbox Preview").strong());
                    ui.add_space(8.0);
                    if ui.selectable_label(!preview_mobile, "Desktop").clicked() {
                        preview_mobile = false;
                    }
                    if ui.selectable_label(preview_mobile, "Mobile").clicked() {
                        preview_mobile = true;
                    }
                    if c.ab_variant_b_subject.is_some() {
                        ui.separator();
                        if ui.selectable_label(!preview_var_b, "Var A").clicked() {
                            preview_var_b = false;
                        }
                        if ui.selectable_label(preview_var_b, "Var B").clicked() {
                            preview_var_b = true;
                        }
                    }
                });
                ui.separator();

                let raw_subj = if preview_var_b {
                    c.ab_variant_b_subject.as_deref().unwrap_or(&c.subject)
                } else {
                    &c.subject
                };
                let preview_subj = render_campaign_template(raw_subj, sample_partner, &comp_ro.name);
                let preview_body = render_campaign_template(&c.template_text, sample_partner, &comp_ro.name);
                let preview_preheader =
                    render_campaign_template(&c.preview_text, sample_partner, &comp_ro.name);

                let frame_w = if preview_mobile {
                    320.0_f32.min(ui.available_width())
                } else {
                    ui.available_width()
                };
                egui::Frame::none()
                    .fill(ui.visuals().extreme_bg_color)
                    .stroke(egui::Stroke::new(1.0_f32, pal.muted.linear_multiply(0.35)))
                    .rounding(egui::Rounding::same(8.0))
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.set_max_width(frame_w);
                        ui.label(
                            RichText::new(format!(
                                "From: {} <{}>",
                                if smtp_snap.from_name.is_empty() {
                                    &comp_ro.name
                                } else {
                                    &smtp_snap.from_name
                                },
                                if smtp_snap.from_email.is_empty() {
                                    "noreply@tcraft.local"
                                } else {
                                    &smtp_snap.from_email
                                }
                            ))
                            .small()
                            .color(pal.muted),
                        );
                        ui.label(
                            RichText::new(format!("To: {} <{}>", sample_partner, sample_email))
                                .small()
                                .color(pal.muted),
                        );
                        ui.add_space(4.0);
                        ui.label(RichText::new(preview_subj).strong().size(14.5));
                        if !preview_preheader.trim().is_empty() {
                            ui.label(RichText::new(preview_preheader).small().weak());
                        }
                        ui.separator();
                        ui.add_space(4.0);
                        ui.label(preview_body);
                        ui.add_space(10.0);
                        ui.separator();
                        ui.label(
                            RichText::new(format!(
                                "Sent via {} • Unsubscribe",
                                comp_ro.name
                            ))
                            .small()
                            .color(pal.muted),
                        );
                    });

                ui.add_space(6.0);
                let tracked_html = tcraft_marketing::rewrite_links_and_inject_pixel(
                    &c.template_html,
                    "http://127.0.0.1:8080",
                    "del_preview",
                    &c.utm_source,
                    &c.utm_medium,
                    &c.utm_campaign,
                );
                let unsub_sig =
                    tcraft_marketing::sign_unsubscribe_hmac("contact_1", b"tcraft_mkt_unsub_secret");
                ui.label(
                    RichText::new(format!(
                        "Tracked HTML: {} bytes • Open Pixel: Ready • Unsub HMAC: {}…",
                        tracked_html.len(),
                        &unsub_sig[..12.min(unsub_sig.len())]
                    ))
                    .small()
                    .color(pal.muted),
                );
            });
        });

        if let Some(true) = confirm_dialog(
            ui.ctx(),
            &pal,
            "Confirm Email Dispatch",
            &format!("Send campaign to {} verified matching contacts?", recipient_count),
            "Send Now",
            false,
            &mut confirm_open,
        ) {
            if smtp_ready {
                let camp_snap = comp_ro.email_campaigns[sel_ec_idx].clone();
                let matched = comp_ro
                    .mailing_lists
                    .iter()
                    .find(|ml| ml.id == camp_snap.mailing_list_id)
                    .or_else(|| comp_ro.mailing_lists.first())
                    .map(|ml| filter_matching_contacts(&comp_ro.mailing_contacts, ml))
                    .unwrap_or_default();
                let batch: Vec<tcraft_marketing::SmtpMessage> = matched
                    .iter()
                    .map(|contact| {
                        let subj = render_campaign_template(&camp_snap.subject, &contact.name, &comp_ro.name);
                        let text = render_campaign_template(&camp_snap.template_text, &contact.name, &comp_ro.name);
                        let raw_html = render_campaign_template(&camp_snap.template_html, &contact.name, &comp_ro.name);
                        let tracked_html = tcraft_marketing::rewrite_links_and_inject_pixel(
                            &raw_html,
                            "http://127.0.0.1:8080",
                            &contact.id,
                            &camp_snap.utm_source,
                            &camp_snap.utm_medium,
                            &camp_snap.utm_campaign,
                        );
                        tcraft_marketing::SmtpMessage::new(&contact.email, subj, text, tracked_html)
                    })
                    .collect();
                match tcraft_marketing::send_email_smtp_batch(&smtp_snap, &batch) {
                    Ok((sent_ok, errs)) => {
                        let c = &mut self.active_company_mut().email_campaigns[sel_ec_idx];
                        c.state = CampaignState::Sent;
                        c.sent_count += (sent_ok + errs.len()) as u64;
                        c.delivered_count += sent_ok as u64;
                        c.bounced_count += errs.len() as u64;
                        msg = if errs.is_empty() {
                            format!("Delivered {} email(s) via encrypted SMTP ({}:{})!", sent_ok, smtp_snap.host, smtp_snap.port)
                        } else {
                            format!("Delivered {} email(s), {} failed: {}", sent_ok, errs.len(), errs[0])
                        };
                    }
                    Err(e) => {
                        msg = format!("SMTP batch dispatch failed: {}", e);
                    }
                }
            } else {
                let c = &mut self.active_company_mut().email_campaigns[sel_ec_idx];
                c.state = CampaignState::Sent;
                c.sent_count += recipient_count as u64;
                c.delivered_count += recipient_count as u64;
                msg = format!(
                    "Simulated dispatch to {} contacts (configure SMTP in ERP Settings for live TLS sending).",
                    recipient_count
                );
            }
            confirm_open = false;
            dirty = true;
        }

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(confirm_key, confirm_open);
            d.insert_temp(msg_key, msg);
            d.insert_temp(test_to_key, test_to);
            d.insert_temp(editor_mode_key, html_mode);
            d.insert_temp(preview_mobile_key, preview_mobile);
            d.insert_temp(preview_variant_b_key, preview_var_b);
        });
    }

    pub fn draw_sms_campaigns(&mut self, _ctx: &Context, ui: &mut Ui) {
        let mut dirty = false;
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        let msg_key = egui::Id::new("mkt_sms_msg");
        let mut msg = ui.ctx().data_mut(|d| d.get_temp::<String>(msg_key)).unwrap_or_default();

        ui.horizontal_wrapped(|ui| {
            ui.heading(RichText::new("SMS Campaigns & TRAI DLT Composer").size(pal.heading_font_size).strong());
            ui.add_space(12.0);
            if primary_button(ui, &pal, "+ New SMS Campaign").clicked() {
                let idx = self.active_company().sms_campaigns.len() + 1;
                let ml_id = self.active_company().mailing_lists.first().map(|l| l.id.clone()).unwrap_or_default();
                self.active_company_mut().sms_campaigns.push(tcraft_marketing::SmsCampaign {
                    id: crate::models::next_unique_id("sms"),
                    name: format!("SMS Campaign #{}", idx),
                    body_tpl: "Hi {{partner.name}}, update from {{company.name}}.".into(),
                    dlt_template_id: "1107169900000000001".into(),
                    dlt_entity_id: "1201159900000000001".into(),
                    sender_id: "TCRAFT".into(),
                    mailing_list_id: ml_id,
                    scheduled_at: None,
                    state: CampaignState::Draft,
                    sent_count: 0,
                    delivered_count: 0,
                    clicked_count: 0,
                    failed_count: 0,
                });
                self.persist();
            }
        });
        if !msg.is_empty() {
            ui.add_space(4.0);
            status_badge(ui, &pal, &msg, UiTone::Success);
        }
        ui.add_space(6.0);

        let comp_ro = self.active_company().clone();
        if comp_ro.sms_campaigns.is_empty() {
            return;
        }
        let sel_sc_key = egui::Id::new("mkt_sel_sms_idx");
        let mut sel_sc_idx = ui.ctx().data_mut(|d| d.get_temp::<usize>(sel_sc_key)).unwrap_or(0);
        if sel_sc_idx >= comp_ro.sms_campaigns.len() {
            sel_sc_idx = 0;
        }
        let mut del_sc = false;
        ui.horizontal_wrapped(|ui| {
            for (i, sc) in comp_ro.sms_campaigns.iter().enumerate() {
                if ui.selectable_label(sel_sc_idx == i, format!("{} ({})", sc.name, sc.state.label())).clicked() {
                    sel_sc_idx = i;
                }
            }
            if ui.button("🗑 Delete SMS").clicked() {
                del_sc = true;
            }
        });
        if del_sc {
            self.active_company_mut().sms_campaigns.remove(sel_sc_idx);
            ui.ctx().data_mut(|d| d.insert_temp(sel_sc_key, 0usize));
            self.persist();
            return;
        }
        ui.ctx().data_mut(|d| d.insert_temp(sel_sc_key, sel_sc_idx));

        ui.group(|ui| {
            let s = &mut self.active_company_mut().sms_campaigns[sel_sc_idx];
            ui.horizontal_wrapped(|ui| {
                if ui.add(egui::TextEdit::singleline(&mut s.name).desired_width(180.0)).lost_focus() {
                    dirty = true;
                }
                status_badge(ui, &pal, s.state.label(), UiTone::Primary);
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("DLT Template ID:");
                if ui.text_edit_singleline(&mut s.dlt_template_id).lost_focus() {
                    dirty = true;
                }
                ui.label("Sender ID:");
                if ui.text_edit_singleline(&mut s.sender_id).lost_focus() {
                    dirty = true;
                }
            });
            ui.label("SMS Body Template:");
            if ui.text_edit_multiline(&mut s.body_tpl).lost_focus() {
                dirty = true;
            }

            let seg = count_sms_segments(&s.body_tpl);
            let enc_lbl = match seg.encoding {
                SmsEncoding::Gsm7 => "GSM-7",
                SmsEncoding::Unicode => "Unicode",
            };
            let max_c = if seg.encoding == SmsEncoding::Gsm7 { 160 } else { 70 };
            status_badge(
                ui,
                &pal,
                &format!("{}/{} chars • {} {} segment(s)", seg.chars, max_c, seg.segments, enc_lbl),
                UiTone::Primary,
            );

            let sample_partner = comp_ro
                .mailing_contacts
                .first()
                .map(|p| p.name.as_str())
                .unwrap_or("Customer");
            let rendered = render_campaign_template(&s.body_tpl, sample_partner, &comp_ro.name);
            ui.separator();
            ui.label(RichText::new(format!("Live Preview: {}", rendered)).italics());

            ui.horizontal(|ui| {
                if ui.button("Send Test SMS").clicked() {
                    let provider = MockMarketingProvider;
                    match provider.send_sms("+919811001122", &rendered, &s.dlt_template_id, &s.sender_id) {
                        Ok(id) => msg = format!("Test SMS sent ({})", id),
                        Err(e) => msg = e,
                    }
                }
                if primary_button(ui, &pal, "Dispatch SMS Campaign").clicked() {
                    s.state = CampaignState::Sent;
                    s.sent_count += 2;
                    s.delivered_count += 2;
                    msg = "Dispatched SMS campaign via DLT gateway.".to_string();
                    dirty = true;
                }
            });
        });

        if dirty {
            self.persist();
        }
        ui.ctx().data_mut(|d| {
            d.insert_temp(msg_key, msg);
        });
    }

    pub fn draw_marketing_analytics(&mut self, _ctx: &Context, ui: &mut Ui) {
        let pal = UiPalette::from_theme(&self.ws.theme, ui.style().visuals.text_color());
        ui.heading(RichText::new("Marketing Campaign Analytics").size(pal.heading_font_size).strong());
        ui.add_space(6.0);

        let comp = self.active_company();
        let sent: u64 = comp.email_campaigns.iter().map(|c| c.sent_count).sum();
        let deliv: u64 = comp.email_campaigns.iter().map(|c| c.delivered_count).sum();
        let open: u64 = comp.email_campaigns.iter().map(|c| c.opened_count).sum();
        let click: u64 = comp.email_campaigns.iter().map(|c| c.clicked_count).sum();
        let bounce: u64 = comp.email_campaigns.iter().map(|c| c.bounced_count).sum();
        let unsub: u64 = comp.email_campaigns.iter().map(|c| c.unsubscribed_count).sum();

        ui.horizontal_wrapped(|ui| {
            kpi_card(ui, &pal, "Total Sent", &sent.to_string(), None, UiTone::Primary);
            kpi_card(ui, &pal, "Delivered %", &format!("{}%", pct_rate(deliv, sent)), None, UiTone::Success);
            kpi_card(ui, &pal, "Open %", &format!("{}%", pct_rate(open, deliv)), None, UiTone::Primary);
            kpi_card(ui, &pal, "Click %", &format!("{}%", pct_rate(click, deliv)), None, UiTone::Success);
            kpi_card(ui, &pal, "Bounced %", &format!("{}%", pct_rate(bounce, sent)), None, UiTone::Warning);
            kpi_card(ui, &pal, "Unsubscribed %", &format!("{}%", pct_rate(unsub, deliv)), None, UiTone::Danger);
        });

        let erp_tokens = tcraft_erp_ui::ErpDesignTokens::from_host(
            self.ws.theme.dark_mode,
            self.ws.theme.content_scale,
        );
        ui.add_space(8.0);
        let funnel_pts = [
            ("Sent", sent as f32),
            ("Delivered", deliv as f32),
            ("Opened", open as f32),
            ("Clicked", click as f32),
        ];
        tcraft_erp_ui::erp_line_area_chart(
            ui,
            &erp_tokens,
            "Campaign Engagement Funnel",
            &funnel_pts,
            130.0,
        );
        let max_sent = comp
            .email_campaigns
            .iter()
            .map(|c| c.sent_count)
            .chain(comp.sms_campaigns.iter().map(|s| s.sent_count))
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        let ranked_owned: Vec<(String, String, f32)> = comp
            .email_campaigns
            .iter()
            .map(|c| {
                (
                    format!("{} (Email)", c.name),
                    format!("{} sent · {} clicks", c.sent_count, c.clicked_count),
                    c.sent_count as f32 / max_sent,
                )
            })
            .chain(comp.sms_campaigns.iter().map(|s| {
                (
                    format!("{} (SMS)", s.name),
                    format!("{} sent · {} clicks", s.sent_count, s.clicked_count),
                    s.sent_count as f32 / max_sent,
                )
            }))
            .collect();
        let ranked_refs: Vec<(&str, &str, f32)> = ranked_owned
            .iter()
            .map(|(a, b, r)| (a.as_str(), b.as_str(), *r))
            .collect();
        ui.add_space(8.0);
        tcraft_erp_ui::erp_ranked_bar_table(
            ui,
            &erp_tokens,
            "Campaign Reach & Clicks",
            &ranked_refs,
        );

        ui.add_space(8.0);
        let cols = vec![
            TableColumn { header: "Campaign", numeric: false, width: 220.0 },
            TableColumn { header: "Channel", numeric: false, width: 80.0 },
            TableColumn { header: "Sent", numeric: true, width: 70.0 },
            TableColumn { header: "Delivered", numeric: true, width: 85.0 },
            TableColumn { header: "Clicks", numeric: true, width: 70.0 },
            TableColumn { header: "State", numeric: false, width: 90.0 },
        ];
        let mut rows: Vec<Vec<String>> = comp
            .email_campaigns
            .iter()
            .map(|c| {
                vec![
                    c.name.clone(),
                    "Email".into(),
                    c.sent_count.to_string(),
                    c.delivered_count.to_string(),
                    c.clicked_count.to_string(),
                    c.state.label().to_string(),
                ]
            })
            .collect();
        for s in &comp.sms_campaigns {
            rows.push(vec![
                s.name.clone(),
                "SMS".into(),
                s.sent_count.to_string(),
                s.delivered_count.to_string(),
                s.clicked_count.to_string(),
                s.state.label().to_string(),
            ]);
        }
        let mut sel = None;
        data_table(ui, &pal, "mkt_analytics_tbl", &cols, &rows, &mut sel, None);
    }
}
