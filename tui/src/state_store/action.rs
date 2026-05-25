#[derive(Debug, Clone)]
pub enum Action {
    ConnectToServerRequest { user: String, ip: String, pw: String },
    UseHostRequest,
    SendMessage { content: String },
    SelectRoom { room: String },
    Exit,
}
