use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px, relative,
};

use litecord_comp::{
    ActiveTheme as _, Button, ButtonVariants, Input, InputState, Label, OtpInput, OtpState, Sizable, body, h_flex,
};

use crate::{
    api::{AuthResult, DiscordSession, MfaMethod, auth},
    session::{StoredSession, get_active_session_info, list_all_sessions, load_session_by_id, save_session},
};

#[derive(Debug, Clone)]
enum LoginScreen {
    Credentials,
    Mfa {
        ticket: String,
        user_id: Option<String>,
        methods: Vec<MfaMethod>,
        selected_method: MfaMethod,
        sms_phone: Option<String>,
    },
    IpAuth {
        login_instance_id: String,
    },
    SwitchPin {
        session: StoredSession,
    },
    Loading,
}

pub struct LoginView {
    email_input_state: Entity<InputState>,
    password_input_state: Entity<InputState>,
    pin_input_state: Entity<OtpState>,
    mfa_input_state: Entity<OtpState>,
    switch_pin_input_state: Entity<OtpState>,

    screen: LoginScreen,
    error: Option<String>,

    anon_client: Option<reqwest::blocking::Client>,
    login_instance_id: Option<String>,
    fingerprint: Option<String>,
}

#[derive(Debug, Clone)]
pub enum LoginEvent {
    Authenticated { session: DiscordSession, pin: String },
}

impl EventEmitter<LoginEvent> for LoginView {}

impl LoginView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_error(None, window, cx)
    }

    pub fn new_with_active_session(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut view = Self::with_error(None, window, cx);
        if let Ok(Some(session)) = get_active_session_info() {
            view.screen = LoginScreen::SwitchPin { session };
        }
        view
    }

    fn with_error(error: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let email_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Enter your email")
                .multi_line(false)
        });
        let password_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Enter your password")
                .multi_line(false)
                .masked(true)
        });
        let mfa_input_state = cx.new(|cx| OtpState::new(6, window, cx).masked(true));
        let pin_input_state = cx.new(|cx| OtpState::new(6, window, cx).masked(true));
        let switch_pin_input_state = cx.new(|cx| OtpState::new(6, window, cx).masked(true));

        Self {
            email_input_state,
            password_input_state,
            pin_input_state,
            mfa_input_state,
            switch_pin_input_state,
            screen: LoginScreen::Credentials,
            error,
            anon_client: None,
            login_instance_id: None,
            fingerprint: None,
        }
    }

    fn start_switch_pin(&mut self, session: StoredSession, window: &mut Window, cx: &mut Context<Self>) {
        self.switch_pin_input_state.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        self.screen = LoginScreen::SwitchPin { session };
        self.error = None;
        cx.notify();
    }

    fn submit_switch_pin(&mut self, session: StoredSession, _window: &mut Window, cx: &mut Context<Self>) {
        let pin = self.switch_pin_input_state.read(cx).value().to_string();

        if pin.is_empty() {
            self.error = Some("Please enter your PIN.".into());
            cx.notify();
            return;
        }

        match load_session_by_id(&session.user_id, &pin) {
            Ok(Some(loaded)) => match DiscordSession::new(loaded.token, loaded.user_id, loaded.email) {
                Ok(discord_session) => {
                    cx.emit(LoginEvent::Authenticated {
                        session: discord_session,
                        pin,
                    });
                }
                Err(e) => {
                    self.error = Some(format!("Unable to create session client: {}", e));
                    cx.notify();
                }
            },
            Ok(None) => {
                self.error = Some("Session not found.".into());
                cx.notify();
            }
            Err(e) => {
                self.error = Some(format!("Invalid PIN: {}", e));
                cx.notify();
            }
        }
    }

    fn start_login(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let email_value = self.email_input_state.read(cx).value();
        let password_value = self.password_input_state.read(cx).value();

        if email_value.is_empty() || password_value.is_empty() {
            self.error = Some("Please fill in the required fields.".into());
            cx.notify();
            return;
        }

        self.screen = LoginScreen::Loading;
        self.error = None;
        cx.notify();

        let email = email_value.to_string();
        let password = password_value.to_string();

        cx.spawn(async move |view, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { auth::login(&email, &password) })
                .await;

            view.update(cx, |view, cx| match result {
                Ok((auth_result, client, fingerprint)) => {
                    view.anon_client = Some(client);
                    view.fingerprint = Some(fingerprint);
                    view.handle_auth_result(auth_result, cx);
                }
                Err(e) => {
                    view.screen = LoginScreen::Credentials;
                    view.error = Some(e.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn switch_mfa_method(&mut self, method: MfaMethod, window: &mut Window, cx: &mut Context<Self>) {
        if let LoginScreen::Mfa { selected_method, .. } = &mut self.screen {
            *selected_method = method;
        }
        self.mfa_input_state.update(cx, |state, cx| {
            state.set_value("", window, cx);
        });
        self.error = None;
        cx.notify();
    }

    fn send_sms(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        let ticket = match &self.screen {
            LoginScreen::Mfa { ticket, .. } => ticket.clone(),
            _ => return,
        };

        let client = match self.anon_client.clone() {
            Some(c) => c,
            None => {
                self.error = Some("No active login session.".into());
                cx.notify();
                return;
            }
        };

        let fingerprint = self.fingerprint.clone().unwrap_or_default();

        cx.spawn(async move |view, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { auth::send_sms_code(&client, &fingerprint, &ticket) })
                .await;

            view.update(cx, |view, cx| match result {
                Ok(phone) => {
                    if let LoginScreen::Mfa { sms_phone, .. } = &mut view.screen {
                        *sms_phone = Some(phone);
                    }
                    view.error = None;
                    cx.notify();
                }
                Err(e) => {
                    view.error = Some(e.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn submit_mfa(&mut self, ticket: String, _window: &mut Window, cx: &mut Context<Self>) {
        let mfa_value = self.mfa_input_state.read(cx).value();

        if mfa_value.is_empty() {
            self.error = Some("Please enter the MFA code.".into());
            cx.notify();
            return;
        }

        let mfa_type = match &self.screen {
            LoginScreen::Mfa { selected_method, .. } => match selected_method {
                MfaMethod::Totp => "totp".to_string(),
                MfaMethod::Sms => "sms".to_string(),
                MfaMethod::Backup => "backup".to_string(),
            },
            _ => "totp".to_string(),
        };

        let (methods_for_error, selected_for_error, sms_phone_for_error, user_id_from_login) = match &self.screen {
            LoginScreen::Mfa {
                methods,
                selected_method,
                sms_phone,
                user_id,
                ..
            } => (
                methods.clone(),
                selected_method.clone(),
                sms_phone.clone(),
                user_id.clone(),
            ),
            _ => (vec![], MfaMethod::Totp, None, None),
        };

        let client = match self.anon_client.clone() {
            Some(c) => c,
            None => {
                self.error = Some("No active login session.".into());
                cx.notify();
                return;
            }
        };

        self.screen = LoginScreen::Loading;
        self.error = None;

        let code = mfa_value.to_string();
        let email = self.email_input_state.read(cx).value().to_string();
        let login_instance_id = self.login_instance_id.clone();
        let fingerprint = self.fingerprint.clone().unwrap_or_default();
        let ticket_for_spawn = ticket.clone();
        let ticket_for_error = ticket.clone();
        let user_id_for_error = user_id_from_login.clone();

        cx.spawn(async move |view, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    auth::send_mfa(
                        &client,
                        &fingerprint,
                        &ticket_for_spawn,
                        login_instance_id.as_deref(),
                        &code,
                        &mfa_type,
                    )
                })
                .await;

            view.update(cx, |view, cx| match result {
                Ok(success) => {
                    // Discord's MFA endpoint sometimes omits user_id in the response.
                    // Fall back to the user_id received during the initial /auth/login call.
                    let user_id = if success.user_id.is_empty() {
                        user_id_from_login.unwrap_or_default()
                    } else {
                        success.user_id
                    };
                    let session = StoredSession {
                        token: success.token,
                        user_id,
                        email: email.clone(),
                    };
                    view.finish_login_auth(session, cx);
                }
                Err(error) => {
                    view.screen = LoginScreen::Mfa {
                        ticket: ticket_for_error,
                        user_id: user_id_for_error,
                        methods: methods_for_error,
                        selected_method: selected_for_error,
                        sms_phone: sms_phone_for_error,
                    };
                    view.error = Some(error.to_string());
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    fn handle_auth_result(&mut self, result: AuthResult, cx: &mut Context<Self>) {
        match result {
            AuthResult::Success(success) => {
                let email = self.email_input_state.read(cx).value().to_string();
                let session = StoredSession {
                    token: success.token,
                    user_id: success.user_id,
                    email,
                };
                self.finish_login_auth(session, cx);
            }
            AuthResult::MfaRequired {
                ticket,
                user_id,
                login_instance_id,
                methods,
            } => {
                self.login_instance_id = login_instance_id;
                let selected_method = if methods.iter().any(|m| matches!(m, MfaMethod::Totp)) {
                    MfaMethod::Totp
                } else if methods.iter().any(|m| matches!(m, MfaMethod::Sms)) {
                    MfaMethod::Sms
                } else {
                    MfaMethod::Backup
                };
                self.screen = LoginScreen::Mfa {
                    ticket,
                    user_id,
                    methods,
                    selected_method,
                    sms_phone: None,
                };
                cx.notify();
            }
            AuthResult::IpAuthRequired { login_instance_id } => {
                self.screen = LoginScreen::IpAuth { login_instance_id };
                cx.notify();
            }
            AuthResult::RequiresAction { actions } => {
                self.screen = LoginScreen::Credentials;
                self.error = Some(format!("Account action required before login: {}", actions.join(", ")));
                cx.notify();
            }
        }
    }

    /// Called after a fresh credential/MFA login. Saves the session to disk then emits Authenticated.
    fn finish_login_auth(&mut self, session: StoredSession, cx: &mut Context<Self>) {
        let pin = self.pin_input_state.read(cx).value().to_string();

        if let Err(e) = save_session(&session, &pin) {
            self.screen = LoginScreen::Credentials;
            self.error = Some(format!("Unable to save the session: {}", e));
            cx.notify();
            return;
        }

        match DiscordSession::new(session.token, session.user_id, session.email) {
            Ok(discord_session) => {
                cx.emit(LoginEvent::Authenticated {
                    session: discord_session,
                    pin,
                });
            }
            Err(e) => {
                self.screen = LoginScreen::Credentials;
                self.error = Some(format!("Unable to create session client: {}", e));
                cx.notify();
            }
        }
    }
}

impl Render for LoginView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = self.screen.clone();
        let error = self.error.clone();

        let content: AnyElement = match screen {
            LoginScreen::Credentials => {
                let email_input = Input::new(&self.email_input_state).cleanable(true);
                let password_input = Input::new(&self.password_input_state).cleanable(true).mask_toggle();
                let pin_input = OtpInput::new(&self.pin_input_state).large();

                let mut content_div = div()
                    .flex()
                    .flex_col()
                    .p_2()
                    .gap_2()
                    .min_w(relative(0.9))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(Label::new("Email or Phone number"))
                            .child(email_input),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(Label::new("Password"))
                            .child(password_input),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(Label::new("PIN (create a PIN for protect your local data)"))
                            .child(pin_input),
                    );

                if let Some(msg) = error {
                    content_div = content_div.child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().danger_active)
                            .child(SharedString::from(msg)),
                    );
                }

                let this = cx.weak_entity();
                let login_button = Button::new("submit")
                    .on_click(move |_event, window, cx| {
                        if let Some(view) = this.upgrade() {
                            view.update(cx, |view, cx| {
                                view.start_login(window, cx);
                            });
                        }
                    })
                    .label("Login")
                    .primary()
                    .w_full();

                content_div.child(login_button).into_any_element()
            }
            LoginScreen::SwitchPin { session } => {
                let switch_pin_input = OtpInput::new(&self.switch_pin_input_state).large();
                let display_email = SharedString::from(session.email.clone());
                let session_for_submit = session.clone();
                let this = cx.weak_entity();
                let this2 = cx.weak_entity();

                let mut content_div = div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().accent_foreground)
                            .child("Enter your PIN"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().secondary_foreground)
                            .text_center()
                            .child(SharedString::from(format!(
                                "Enter the PIN to unlock the session for {}",
                                display_email
                            ))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(Label::new("PIN").text_center())
                            .child(switch_pin_input),
                    );

                if let Some(msg) = error {
                    content_div = content_div.child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().danger_active)
                            .child(SharedString::from(msg)),
                    );
                }

                let unlock_button = Button::new("unlock")
                    .on_click(move |_, window, cx| {
                        if let Some(view) = this.upgrade() {
                            view.update(cx, |view, cx| {
                                view.submit_switch_pin(session_for_submit.clone(), window, cx);
                            });
                        }
                    })
                    .label("Unlock")
                    .primary()
                    .w_full();

                let cancel_button = Button::new("cancel_switch")
                    .on_click(move |_, _window, cx| {
                        if let Some(view) = this2.upgrade() {
                            view.update(cx, |view, cx| {
                                view.screen = LoginScreen::Credentials;
                                view.error = None;
                                cx.notify();
                            });
                        }
                    })
                    .label("Cancel")
                    .secondary()
                    .w_full();

                content_div.child(unlock_button).child(cancel_button).into_any_element()
            }
            LoginScreen::Mfa {
                ticket,
                user_id: _,
                methods,
                selected_method,
                sms_phone,
            } => {
                let has_totp = methods.iter().any(|m| matches!(m, MfaMethod::Totp));
                let has_sms = methods.iter().any(|m| matches!(m, MfaMethod::Sms));
                let show_tabs = has_totp && has_sms;
                let is_sms = matches!(selected_method, MfaMethod::Sms);
                let is_totp_selected = matches!(selected_method, MfaMethod::Totp);
                let sms_already_sent = sms_phone.is_some();
                let can_submit = !is_sms || sms_already_sent;

                let ticket_for_submit = ticket.clone();
                let this = cx.weak_entity();

                let mut content_div = div().flex().flex_col().gap_4().child(
                    div()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(cx.theme().accent_foreground)
                        .child("Two-factor authentication"),
                );

                if show_tabs {
                    let this1 = this.clone();
                    let totp_tab = {
                        let btn = Button::new("tab_totp")
                            .on_click(move |_, window, cx| {
                                if let Some(view) = this1.upgrade() {
                                    view.update(cx, |view, cx| {
                                        view.switch_mfa_method(MfaMethod::Totp, window, cx);
                                    });
                                }
                            })
                            .label("Authenticator App");
                        if is_totp_selected { btn.primary() } else { btn }
                    };

                    let this2 = this.clone();
                    let sms_tab = {
                        let btn = Button::new("tab_sms")
                            .on_click(move |_, window, cx| {
                                if let Some(view) = this2.upgrade() {
                                    view.update(cx, |view, cx| {
                                        view.switch_mfa_method(MfaMethod::Sms, window, cx);
                                    });
                                }
                            })
                            .label("SMS");
                        if !is_totp_selected { btn.primary() } else { btn }
                    };

                    content_div = content_div.child(div().flex().flex_row().gap_2().child(totp_tab).child(sms_tab));
                }

                if is_sms {
                    match sms_phone {
                        None => {
                            let this3 = this.clone();
                            content_div = content_div
                                .child(
                                    div()
                                        .text_sm()
                                        .text_center()
                                        .text_color(cx.theme().secondary_foreground)
                                        .child("Click the button below to receive a verification code by SMS."),
                                )
                                .child(
                                    Button::new("send_sms")
                                        .on_click(move |_, window, cx| {
                                            if let Some(view) = this3.upgrade() {
                                                view.update(cx, |view, cx| {
                                                    view.send_sms(window, cx);
                                                });
                                            }
                                        })
                                        .label("Send SMS code")
                                        .primary()
                                        .w_full(),
                                );
                        }
                        Some(phone) => {
                            let phone_msg = SharedString::from(format!("Code sent to {phone}. Check your messages."));
                            let mfa_input = OtpInput::new(&self.mfa_input_state).large();
                            content_div = content_div
                                .child(
                                    div()
                                        .text_sm()
                                        .text_center()
                                        .text_color(cx.theme().secondary_foreground)
                                        .child(phone_msg),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(Label::new("SMS code").text_center())
                                        .child(mfa_input),
                                );
                        }
                    }
                } else {
                    let (label, description) = if matches!(selected_method, MfaMethod::Backup) {
                        ("Backup code", "Enter one of your backup codes.")
                    } else {
                        (
                            "Authentication code (TOTP)",
                            "Open your authenticator app and enter the 6-digit code.",
                        )
                    };

                    let mfa_input = OtpInput::new(&self.mfa_input_state).large();
                    content_div = content_div
                        .child(
                            div()
                                .text_sm()
                                .text_center()
                                .text_color(cx.theme().secondary_foreground)
                                .child(description),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(Label::new(label).text_center())
                                .child(mfa_input),
                        );
                }

                if let Some(msg) = error {
                    content_div = content_div.child(
                        div()
                            .text_sm()
                            .text_center()
                            .text_color(cx.theme().danger_active)
                            .child(SharedString::from(msg)),
                    );
                }

                if can_submit {
                    let this_verify = this.clone();
                    let verify_button = Button::new("verify")
                        .on_click(move |_, window, cx| {
                            if let Some(view) = this_verify.upgrade() {
                                view.update(cx, |view, cx| {
                                    view.submit_mfa(ticket_for_submit.clone(), window, cx);
                                });
                            }
                        })
                        .label("Login")
                        .primary()
                        .w_full();
                    content_div = content_div.child(verify_button);
                }

                // Back button — always visible so the user can abort MFA
                let back_button = Button::new("mfa_back")
                    .on_click(move |_, _window, cx| {
                        if let Some(view) = this.upgrade() {
                            view.update(cx, |view, cx| {
                                view.screen = LoginScreen::Credentials;
                                view.error = None;
                                cx.notify();
                            });
                        }
                    })
                    .label("Back")
                    .secondary()
                    .w_full();
                content_div = content_div.child(back_button);

                content_div.into_any_element()
            }
            LoginScreen::Loading => div()
                .flex()
                .items_center()
                .justify_center()
                .py_8()
                .child(div().child(Label::new("Connection...")))
                .into_any_element(),
            LoginScreen::IpAuth { login_instance_id: _ } => {
                let this = cx.weak_entity();

                let mut content_div = div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(cx.theme().accent_foreground)
                            .child("New login location"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().secondary_foreground)
                            .text_center()
                            .child(
                                "Discord has detected a login from a new location. \
                                 Please check your email and click the verification link, \
                                 then try logging in again.",
                            ),
                    );

                if let Some(msg) = error {
                    content_div = content_div.child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().danger_active)
                            .child(SharedString::from(msg)),
                    );
                }

                content_div
                    .child(
                        Button::new("ip_auth_retry")
                            .on_click(move |_, _window, cx| {
                                if let Some(view) = this.upgrade() {
                                    view.update(cx, |view, cx| {
                                        view.screen = LoginScreen::Credentials;
                                        view.error = None;
                                        cx.notify();
                                    });
                                }
                            })
                            .label("Try Again")
                            .primary()
                            .w_full(),
                    )
                    .into_any_element()
            }
        };

        let loaded_sessions = list_all_sessions().expect("Can't list all sessions");

        let list_session = loaded_sessions
            .into_iter()
            .map(|(session, _)| {
                let this = cx.weak_entity();
                let session_for_click = session.clone();

                h_flex()
                    .flex_row()
                    .gap_5()
                    .child(Label::new(session.email.clone()).secondary(format!("\n{}", session.user_id)))
                    .child(
                        Button::new(format!("switch_{}", session.user_id))
                            .on_click(move |_, window, cx| {
                                if let Some(view) = this.upgrade() {
                                    view.update(cx, |view, cx| {
                                        view.start_switch_pin(session_for_click.clone(), window, cx);
                                    });
                                }
                            })
                            .label("Switch")
                            .secondary(),
                    )
            })
            .collect::<Vec<_>>();

        let arch = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .size_full()
            .bg(cx.theme().background)
            .gap_5()
            .child(
                h_flex()
                    .flex_col()
                    .w(px(380.))
                    .h_auto()
                    .p_5()
                    .gap_2()
                    .bg(cx.theme().background)
                    .border_1()
                    .border_color(cx.theme().border)
                    .rounded(cx.theme().radius)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_2()
                            .pb_6()
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::BOLD)
                                    .child(Label::new("Welcome to Quarrel")),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .child(Label::new("").secondary("Connect to your Discord account")),
                            ),
                    )
                    .child(content),
            )
            .child(
                h_flex()
                    .flex_col()
                    .w(px(380.))
                    .h_auto()
                    .p_5()
                    .gap_2()
                    .bg(cx.theme().background)
                    .border_1()
                    .border_color(cx.theme().border)
                    .rounded(cx.theme().radius)
                    .children(list_session),
            );

        body(arch, "Litecord - Login (Discord alternative low RAM)", cx)
    }
}
