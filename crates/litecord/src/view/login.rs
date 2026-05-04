use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px, relative,
};

use litecord_comp::{ActiveTheme as _, Button, ButtonVariants, Input, InputState, Label, body, h_flex};

use crate::{
    api::{AuthResult, DiscordSession, MfaMethod, auth},
    session::{StoredSession, save_session},
};

#[derive(Debug, Clone)]
enum LoginScreen {
    Credentials,
    Mfa { ticket: String, methods: Vec<MfaMethod> },
    IpAuth { login_instance_id: String },
    Loading,
}

pub struct LoginView {
    email_input_state: Entity<InputState>,
    password_input_state: Entity<InputState>,
    pin_input_state: Entity<InputState>,
    mfa_input_state: Entity<InputState>,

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
        let mfa_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Enter your mfa auth code")
                .multi_line(false)
                .masked(true)
        });
        let pin_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Enter your pin code")
                .multi_line(false)
                .masked(true)
        });

        Self {
            email_input_state,
            password_input_state,
            pin_input_state,
            mfa_input_state,
            screen: LoginScreen::Credentials,
            error: None,
            anon_client: None,
            login_instance_id: None,
            fingerprint: None,
        }
    }

    pub fn new_empty(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_error(None, window, cx)
    }

    pub fn new_with_error(msg: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_error(Some(msg), window, cx)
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
        let mfa_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Enter your mfa auth code")
                .multi_line(false)
                .masked(true)
        });
        let pin_input_state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Enter your pin code")
                .multi_line(false)
                .masked(true)
        });

        Self {
            email_input_state,
            password_input_state,
            pin_input_state,
            mfa_input_state,
            screen: LoginScreen::Credentials,
            error,
            anon_client: None,
            login_instance_id: None,
            fingerprint: None,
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

    fn submit_mfa(&mut self, ticket: String, _window: &mut Window, cx: &mut Context<Self>) {
        let mfa_value = self.mfa_input_state.read(cx).value();

        if mfa_value.is_empty() {
            self.error = Some("Please enter the MFA code.".into());
            cx.notify();
            return;
        }

        let client = match self.anon_client.take() {
            Some(c) => c,
            None => {
                self.error = Some("No active login session.".into());
                cx.notify();
                return;
            }
        };

        self.screen = LoginScreen::Loading;
        self.error = None;
        cx.notify();

        let code = mfa_value.to_string();
        let email = self.email_input_state.read(cx).value().to_string();
        let login_instance_id = self.login_instance_id.clone();
        let fingerprint = self.fingerprint.clone().unwrap_or_default();
        let ticket_for_spawn = ticket.clone();
        let ticket_for_error = ticket.clone();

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
                        "totp",
                    )
                })
                .await;

            view.update(cx, |view, cx| match result {
                Ok(success) => {
                    let session = StoredSession {
                        token: success.token,
                        user_id: success.user_id,
                        email: email.clone(),
                    };
                    view.finish_auth(session, cx);
                }
                Err(error) => {
                    view.screen = LoginScreen::Mfa {
                        ticket: ticket_for_error,
                        methods: vec![],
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
                self.finish_auth(session, cx);
            }
            AuthResult::MfaRequired {
                ticket,
                login_instance_id,
                methods,
            } => {
                // Reset the MFA input by replacing the entity
                self.login_instance_id = login_instance_id;
                self.screen = LoginScreen::Mfa { ticket, methods };
                cx.notify();
            }
            AuthResult::IpAuthRequired { login_instance_id } => {
                self.screen = LoginScreen::IpAuth { login_instance_id };
                cx.notify();
            }
            AuthResult::RequiresAction { actions: _ } => {}
        }
    }

    fn finish_auth(&mut self, session: StoredSession, cx: &mut Context<Self>) {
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
                let pin_input = Input::new(&self.pin_input_state).cleanable(true).mask_toggle();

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
            LoginScreen::Loading => div()
                .flex()
                .items_center()
                .justify_center()
                .py_8()
                .child(div().child(Label::new("Connection...")))
                .into_any_element(),
            _ => div().child(Label::new("Method not implemented")).into_any_element(),
        };

        let arch = div()
            .flex()
            .items_center()
            .justify_center()
            .size_full()
            .bg(cx.theme().background)
            .child(
                h_flex()
                    .flex_col()
                    .w(px(640.))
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
            );

        body(arch, "Litecord - Discord alternative low RAM", cx)
    }
}
