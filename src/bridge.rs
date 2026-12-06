//! The `Greeter` QML element: lists users and sessions, runs the login on a
//! worker thread and reports back to QML.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QStringList, users)]
        #[qproperty(QStringList, sessions)]
        #[qproperty(i32, user_index)]
        #[qproperty(i32, session_index)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, mock)]
        type Greeter = super::GreeterRust;

        #[qinvokable]
        fn login(self: Pin<&mut Greeter>, secret: &QString);

        #[qsignal]
        fn login_succeeded(self: Pin<&mut Greeter>);

        #[qsignal]
        fn login_rejected(self: Pin<&mut Greeter>, message: &QString);

        #[qsignal]
        fn login_failed(self: Pin<&mut Greeter>, message: &QString);
    }

    impl cxx_qt::Threading for Greeter {}
    impl cxx_qt::Initialize for Greeter {}
}

use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QStringList};

use crate::greetd::{self, Outcome};
use crate::sessions::{self, Session, User};

#[derive(Default)]
pub struct GreeterRust {
    users: QStringList,
    sessions: QStringList,
    user_index: i32,
    session_index: i32,
    busy: bool,
    mock: bool,
    user_list: Vec<User>,
    session_list: Vec<Session>,
}

impl cxx_qt::Initialize for qobject::Greeter {
    fn initialize(mut self: Pin<&mut Self>) {
        let users = sessions::discover_users();
        let list = sessions::discover_sessions();
        let last = sessions::load_last();

        let ui = last
            .user
            .and_then(|l| users.iter().position(|u| u.login == l))
            .unwrap_or(0);
        let si = last
            .session
            .and_then(|id| list.iter().position(|s| s.id == id))
            .unwrap_or(0);

        let user_names: QStringList = users.iter().map(|u| QString::from(&u.display)).collect();
        let session_names: QStringList = list.iter().map(|s| QString::from(&s.name)).collect();

        {
            let mut rust = self.as_mut().rust_mut();
            rust.user_list = users;
            rust.session_list = list;
        }
        self.as_mut().set_users(user_names);
        self.as_mut().set_sessions(session_names);
        self.as_mut().set_user_index(ui as i32);
        self.as_mut().set_session_index(si as i32);
        self.as_mut().set_mock(std::env::var_os("GREETD_SOCK").is_none());
    }
}

impl qobject::Greeter {
    fn login(mut self: Pin<&mut Self>, secret: &QString) {
        if *self.busy() {
            return;
        }
        let user = self.user_list.get(*self.user_index() as usize).cloned();
        let session = self.session_list.get(*self.session_index() as usize).cloned();
        let (Some(user), Some(session)) = (user, session) else {
            self.as_mut()
                .login_failed(&QString::from("Nenhum usuário ou sessão disponível"));
            return;
        };

        self.as_mut().set_busy(true);
        let secret = secret.to_string();
        let thread = self.qt_thread();

        std::thread::spawn(move || {
            let (cmd, env) = session.command();
            let outcome = greetd::login(&user.login, &secret, cmd, env);
            if matches!(outcome, Outcome::Started) {
                sessions::save_last(&user.login, &session.id);
            }
            let _ = thread.queue(move |mut qobj| {
                qobj.as_mut().set_busy(false);
                match outcome {
                    Outcome::Started => qobj.as_mut().login_succeeded(),
                    Outcome::Rejected(m) => qobj.as_mut().login_rejected(&QString::from(&m)),
                    Outcome::Failed(m) => qobj.as_mut().login_failed(&QString::from(&m)),
                }
            });
        });
    }
}
