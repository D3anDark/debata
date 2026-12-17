mod debate;
mod jury;

use std::{
    collections::HashMap,
    net::{SocketAddr, UdpSocket},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    body::Bytes,
    extract::{
        DefaultBodyLimit, Path as UrlPath, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{HeaderMap, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::{any, delete, get, post},
};
use debate::{Action, Debate, Lang, Screen};
use rust_embed::Embed;
use serde::{Deserialize, Serialize};
use tokio::{
    sync::{Semaphore, watch},
    task::JoinSet,
};

/// Upper bound on simultaneously open screens and panels, across all debates.
const MAX_SOCKETS: usize = 1024;
/// Full snapshot resend interval, doubles as a heartbeat for the client watchdog.
const HEARTBEAT: Duration = Duration::from_secs(15);
const KEY_HEADER: &str = "x-debata-key";
/// Marshal codes per debate; judges get one code each on top of these.
const MAX_CODES: usize = 50;
const MAX_LABEL: usize = 60;
const MAX_ROOMS: usize = 500;
/// New debates the whole server accepts per minute.
const CREATE_PER_MINUTE: u32 = 20;
/// A debate nobody changed or watched for this long is deleted.
const ROOM_TTL_MS: u64 = 30 * 24 * 3600 * 1000;
/// A debate left exactly as created goes sooner: nothing in it to lose.
const BLANK_ROOM_TTL_MS: u64 = 24 * 3600 * 1000;
const SWEEP_EVERY: Duration = Duration::from_secs(3600);
const ROOM_ID_LEN: usize = 8;

#[derive(Embed)]
#[folder = "../web/dist/"]
struct Assets;

/// An invitation created by the admin: a marshal code, or a judge's own code.
/// Stored without the display dash.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AccessCode {
    code: String,
    label: String,
    created_at: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    judge: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    id: String,
    key: String,
    #[serde(default)]
    codes: Vec<AccessCode>,
    debate: Debate,
    #[serde(default)]
    updated_at: u64,
}

struct Room {
    id: Arc<str>,
    key: Arc<str>,
    debate: watch::Sender<Debate>,
    codes: watch::Sender<Vec<AccessCode>>,
    /// Set once the room is deleted: sockets close, the saver removes the file.
    gone: watch::Sender<bool>,
    touched: AtomicU64,
}

impl Room {
    fn new(stored: Stored) -> Arc<Self> {
        Arc::new(Self {
            id: stored.id.into(),
            key: stored.key.into(),
            debate: watch::Sender::new(stored.debate),
            codes: watch::Sender::new(stored.codes),
            gone: watch::Sender::new(false),
            touched: AtomicU64::new(stored.updated_at),
        })
    }

    fn stored(&self) -> Stored {
        Stored {
            id: self.id.to_string(),
            key: self.key.to_string(),
            codes: self.codes.borrow().clone(),
            debate: self.debate.borrow().clone(),
            updated_at: self.touched.load(Ordering::Relaxed),
        }
    }
}

#[derive(Clone)]
struct AppState {
    rooms: Arc<RwLock<HashMap<String, Arc<Room>>>>,
    dir: Arc<Path>,
    sockets: Arc<Semaphore>,
    shutdown: watch::Receiver<bool>,
    savers: Arc<Mutex<JoinSet<()>>>,
    /// (minute, debates created in it)
    created: Arc<Mutex<(u64, u32)>>,
}

impl AppState {
    fn room(&self, id: &str) -> Option<Arc<Room>> {
        self.rooms.read().expect("rooms lock").get(id).cloned()
    }

    fn start_saver(&self, room: Arc<Room>) {
        let path = self.dir.join(format!("{}.json", room.id));
        let mut savers = self.savers.lock().expect("savers lock");
        while savers.try_join_next().is_some() {}
        savers.spawn(saver(room, path, self.shutdown.clone()));
    }

    /// Codes are global so a bare code on the home page finds its debate.
    fn key_taken(&self, key: &str) -> bool {
        self.rooms
            .read()
            .expect("rooms lock")
            .values()
            .any(|r| &*r.key == key || r.codes.borrow().iter().any(|c| c.code == key))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot<'a> {
    #[serde(flatten)]
    debate: &'a Debate,
    live: debate::Live,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// What a socket may see: the panel gets every judge's card, a judge only
/// their own, the public none. The jury result is public on the results screen.
fn snapshot_json(debate: &Debate, role: Option<Role>) -> String {
    let snap = Snapshot {
        debate,
        live: debate.live(now_ms()),
    };
    let mut value = serde_json::to_value(&snap).expect("snapshot serializes");
    let map = value.as_object_mut().expect("snapshot is an object");
    let panel = matches!(role, Some(Role::Admin | Role::Marshal));
    match role {
        Some(Role::Admin | Role::Marshal) => {}
        Some(Role::Judge(id)) => {
            let own = serde_json::json!({
                "mode": debate.jury.mode,
                "judges": debate.jury.judges.iter().filter(|j| j.id == id).collect::<Vec<_>>(),
            });
            map.insert("jury".into(), own);
        }
        None => {
            map.remove("jury");
        }
    }
    let result = (panel || debate.screen == Screen::Results)
        .then(|| serde_json::to_value(debate.jury_result()).expect("result serializes"));
    map.insert("juryResult".into(), result.into());
    value.to_string()
}

fn random_id(len: usize) -> String {
    // 30 characters without look-alikes: 10 chars = 49 bits.
    const ALPHABET: &[u8] = b"23456789ABCDEFGHJKMNPQRSTVWXYZ";
    // Bytes past the last whole multiple of 30 are dropped so every character is equally likely.
    const LIMIT: u8 = (256 / ALPHABET.len() * ALPHABET.len()) as u8;
    let mut out = String::with_capacity(len);
    let mut bytes = [0u8; 32];
    while out.len() < len {
        getrandom::fill(&mut bytes).expect("system RNG available");
        out.extend(
            bytes
                .iter()
                .filter(|b| **b < LIMIT)
                .take(len - out.len())
                .map(|b| ALPHABET[*b as usize % ALPHABET.len()] as char),
        );
    }
    out
}

fn random_key() -> String {
    random_id(10)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Role {
    Admin,
    Marshal,
    Judge(u64),
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WhoAmI {
    room: String,
    role: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    judge: Option<u64>,
}

impl WhoAmI {
    fn new(room: &Room, role: Role) -> Self {
        let (name, judge) = match role {
            Role::Admin => ("admin", None),
            Role::Marshal => ("marshal", None),
            Role::Judge(id) => ("judge", Some(id)),
        };
        Self {
            room: room.id.to_string(),
            role: name,
            judge,
        }
    }
}

fn normalize_code(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '-' && !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn role(room: &Room, headers: &HeaderMap) -> Option<Role> {
    role_of(room, headers.get(KEY_HEADER)?.to_str().ok()?)
}

fn role_of(room: &Room, key: &str) -> Option<Role> {
    let k = normalize_code(key);
    if constant_time_eq(k.as_bytes(), room.key.as_bytes()) {
        return Some(Role::Admin);
    }
    room.codes
        .borrow()
        .iter()
        .find(|c| constant_time_eq(k.as_bytes(), c.code.as_bytes()))
        .map(|c| c.judge.map_or(Role::Marshal, Role::Judge))
}

/// Judges fill in their own card and nothing else.
fn allowed(role: Role, action: &Action) -> bool {
    match role {
        Role::Admin | Role::Marshal => true,
        Role::Judge(me) => matches!(
            action,
            Action::ScoreSpeaker { judge, .. }
            | Action::ScoreTeam { judge, .. }
            | Action::SetJudgeWinner { judge, .. } if *judge == me
        ),
    }
}

fn valid_room_id(id: &str) -> bool {
    id.len() == ROOM_ID_LEN
        && id
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

/// Reads every saved debate. A file that does not parse is set aside as
/// `.bad` so the rest still load.
fn load_all(dir: &Path) -> Vec<Stored> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => panic!("Nie można odczytać katalogu {}: {e}", dir.display()),
    };
    let mut rooms = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(stem) = path
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".json"))
        else {
            continue;
        };
        if !valid_room_id(stem) {
            continue;
        }
        if rooms.len() >= MAX_ROOMS {
            eprintln!("Pominięto {}: limit {MAX_ROOMS} debat", path.display());
            continue;
        }
        let parsed = std::fs::read(&path)
            .map_err(|e| e.to_string())
            .and_then(|b| serde_json::from_slice::<Stored>(&b).map_err(|e| e.to_string()));
        match parsed {
            // A running timer stays running: it is wall-clock based and the
            // speaker keeps talking while the server restarts.
            Ok(mut stored) if stored.id == stem => {
                if !stored.debate.is_consistent() {
                    let backup = path.with_extension("json.bad");
                    let _ = std::fs::copy(&path, &backup);
                    eprintln!(
                        "Debata {stem} jest niespójna. Kopia: {}. Przebieg od nowa, klucz i kody zostają.",
                        backup.display()
                    );
                    stored.debate = Debate::new(stored.debate.settings.language);
                }
                let judges: Vec<u64> = stored.debate.jury.judges.iter().map(|j| j.id).collect();
                stored
                    .codes
                    .retain(|c| c.judge.is_none_or(|id| judges.contains(&id)));
                rooms.push(stored);
            }
            Ok(_) => eprintln!(
                "Pominięto {}: id nie zgadza się z nazwą pliku",
                path.display()
            ),
            Err(e) => {
                let backup = path.with_extension("json.bad");
                let _ = std::fs::rename(&path, &backup);
                eprintln!(
                    "Nie udało się odczytać {} ({e}). Kopia: {}.",
                    path.display(),
                    backup.display()
                );
            }
        }
    }
    rooms
}

// The file holds the admin key and access codes, so it is readable by the owner only.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension("json.tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o600);
    let mut file = opts.open(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    std::fs::rename(&tmp, path)
}

fn save(path: &Path, stored: &Stored) {
    let bytes = serde_json::to_vec_pretty(stored).expect("state serializes");
    if let Err(e) = write_atomic(path, &bytes) {
        eprintln!("Zapis {} nie powiódł się: {e}", path.display());
    }
}

/// The only writer of one debate's file: changes are coalesced by the watch
/// channels, so writes stay ordered and at most one is in flight. It also
/// deletes the file, so a delete cannot race a write.
/// Subscribes before returning, so a change sent right after the spawn is not missed.
fn saver(
    room: Arc<Room>,
    path: PathBuf,
    mut shutdown: watch::Receiver<bool>,
) -> impl Future<Output = ()> + Send + 'static {
    let mut debate = room.debate.subscribe();
    let mut codes = room.codes.subscribe();
    let mut gone = room.gone.subscribe();
    async move {
        loop {
            let stop = tokio::select! {
                changed = debate.changed() => changed.is_err(),
                changed = codes.changed() => changed.is_err(),
                _ = gone.changed() => {
                    let p = path.clone();
                    let _ = tokio::task::spawn_blocking(move || std::fs::remove_file(p)).await;
                    return;
                }
                _ = shutdown.changed() => true,
            };
            if !stop {
                room.touched.store(now_ms(), Ordering::Relaxed);
            }
            debate.mark_unchanged();
            codes.mark_unchanged();
            let stored = room.stored();
            let p = path.clone();
            let _ = tokio::task::spawn_blocking(move || save(&p, &stored)).await;
            if stop {
                return;
            }
        }
    }
}

fn expired(room: &Room, now: u64) -> bool {
    let is_blank = room.codes.borrow().is_empty() && {
        let debate = room.debate.borrow();
        *debate == Debate::new(debate.settings.language)
    };
    let ttl = if is_blank {
        BLANK_ROOM_TTL_MS
    } else {
        ROOM_TTL_MS
    };
    room.touched.load(Ordering::Relaxed) < now.saturating_sub(ttl)
}

/// Deletes debates nobody watches and nobody has touched for `ROOM_TTL_MS`,
/// or for `BLANK_ROOM_TTL_MS` when they are still as created.
async fn sweeper(state: AppState, mut shutdown: watch::Receiver<bool>) {
    let mut tick = tokio::time::interval(SWEEP_EVERY);
    loop {
        tokio::select! {
            _ = tick.tick() => {}
            _ = shutdown.changed() => return,
        }
        let mut rooms = state.rooms.write().expect("rooms lock");
        rooms.retain(|_, room| {
            // The map and the saver hold one reference each; more means open sockets.
            let watched = Arc::strong_count(room) > 2;
            if watched {
                room.touched.store(now_ms(), Ordering::Relaxed);
            }
            let keep = watched || !expired(room, now_ms());
            if !keep {
                room.gone.send_replace(true);
            }
            keep
        });
    }
}

/// `error` stays Polish for clients that predate `errorEn`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApiError {
    error: String,
    error_en: String,
}

fn error(status: StatusCode, pl: impl Into<String>, en: impl Into<String>) -> Response {
    let body = ApiError {
        error: pl.into(),
        error_en: en.into(),
    };
    (status, Json(body)).into_response()
}

fn no_room() -> Response {
    error(
        StatusCode::NOT_FOUND,
        "Nie ma takiej debaty. Mogła zostać usunięta.",
        "No such debate. It may have been deleted.",
    )
}

fn bad_key() -> Response {
    error(
        StatusCode::UNAUTHORIZED,
        "Nieprawidłowy kod dostępu",
        "Invalid access code",
    )
}

fn bad_request(detail: impl std::fmt::Display) -> Response {
    error(
        StatusCode::BAD_REQUEST,
        format!("Błędne żądanie: {detail}"),
        format!("Bad request: {detail}"),
    )
}

#[derive(Serialize)]
struct Created {
    id: String,
    key: String,
}

#[derive(Deserialize)]
struct NewDebate {
    #[serde(default)]
    language: Lang,
}

/// The body is optional: no body or an empty one means a Polish debate.
fn new_debate_language(body: &[u8]) -> serde_json::Result<Lang> {
    if body.trim_ascii().is_empty() {
        return Ok(Lang::Pl);
    }
    serde_json::from_slice::<NewDebate>(body).map(|b| b.language)
}

async fn create_debate(State(state): State<AppState>, body: Bytes) -> Response {
    let language = match new_debate_language(&body) {
        Ok(l) => l,
        Err(e) => return bad_request(e),
    };
    {
        let minute = now_ms() / 60_000;
        let mut created = state.created.lock().expect("rate lock");
        if created.0 != minute {
            *created = (minute, 0);
        }
        if created.1 >= CREATE_PER_MINUTE {
            return error(
                StatusCode::TOO_MANY_REQUESTS,
                "Za dużo nowych debat naraz. Spróbuj za minutę.",
                "Too many new debates at once. Try again in a minute.",
            );
        }
        created.1 += 1;
    }
    let room = {
        let mut rooms = state.rooms.write().expect("rooms lock");
        if rooms.len() >= MAX_ROOMS {
            return error(
                StatusCode::SERVICE_UNAVAILABLE,
                "Serwer ma już maksymalną liczbę debat.",
                "The server already has the maximum number of debates.",
            );
        }
        let id = loop {
            let id = random_id(ROOM_ID_LEN);
            if !rooms.contains_key(&id) {
                break id;
            }
        };
        let key = random_key();
        let room = Room::new(Stored {
            id: id.clone(),
            key,
            codes: Vec::new(),
            debate: Debate::new(language),
            updated_at: now_ms(),
        });
        rooms.insert(id, room.clone());
        room
    };
    state.start_saver(room.clone());
    // First write now, so the debate survives a restart before any change.
    room.codes.send_modify(|_| {});
    (
        StatusCode::CREATED,
        Json(Created {
            id: room.id.to_string(),
            key: room.key.to_string(),
        }),
    )
        .into_response()
}

/// Lets a screen tell a deleted debate from a dropped connection.
async fn room_exists(State(state): State<AppState>, UrlPath(id): UrlPath<String>) -> Response {
    match state.room(&id) {
        Some(_) => StatusCode::NO_CONTENT.into_response(),
        None => no_room(),
    }
}

async fn delete_debate(
    State(state): State<AppState>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
) -> Response {
    let Some(room) = state.room(&id) else {
        return no_room();
    };
    if role(&room, &headers) != Some(Role::Admin) {
        return error(
            StatusCode::FORBIDDEN,
            "Debatę usuwa tylko administrator",
            "Only the admin can delete the debate",
        );
    }
    state.rooms.write().expect("rooms lock").remove(&id);
    room.gone.send_replace(true);
    StatusCode::NO_CONTENT.into_response()
}

#[derive(Deserialize)]
struct Join {
    code: String,
}

/// Finds the debate a bare code belongs to.
async fn join(
    State(state): State<AppState>,
    body: Result<Json<Join>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Ok(Json(Join { code })) = body else {
        return error(StatusCode::BAD_REQUEST, "Błędne żądanie", "Bad request");
    };
    let rooms: Vec<Arc<Room>> = state
        .rooms
        .read()
        .expect("rooms lock")
        .values()
        .cloned()
        .collect();
    rooms
        .iter()
        .find_map(|room| role_of(room, &code).map(|r| Json(WhoAmI::new(room, r)).into_response()))
        .unwrap_or_else(bad_key)
}

async fn action(
    State(state): State<AppState>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
    body: Result<Json<Action>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Some(room) = state.room(&id) else {
        return no_room();
    };
    let Some(who) = role(&room, &headers) else {
        return bad_key();
    };
    let Json(mut action) = match body {
        Ok(b) => b,
        Err(e) => return bad_request(e),
    };
    if !allowed(who, &action) {
        return error(
            StatusCode::FORBIDDEN,
            "Sędzia może tylko wypełniać swoją kartę",
            "A judge can only fill in their own ballot",
        );
    }
    if let Action::CoinToss {
        first_is_proposition,
        ..
    } = &mut action
    {
        let mut b = [0u8];
        getrandom::fill(&mut b).expect("system RNG available");
        *first_is_proposition = b[0] & 1 == 1;
    }
    if let Action::DrawSquads { seed, .. } = &mut action {
        let mut b = [0u8; 8];
        getrandom::fill(&mut b).expect("system RNG available");
        *seed = u64::from_le_bytes(b);
    }
    let removed_judge = match action {
        Action::DeleteJudge { id } => Some(id),
        _ => None,
    };
    let mut result = Ok(());
    room.debate.send_if_modified(|d| {
        result = d.apply(action, now_ms());
        result.is_ok()
    });
    match result {
        Ok(()) => {
            if let Some(judge) = removed_judge {
                room.codes.send_if_modified(|codes| {
                    let before = codes.len();
                    codes.retain(|c| c.judge != Some(judge));
                    codes.len() != before
                });
            }
            StatusCode::NO_CONTENT.into_response()
        }
        Err(msg) => error(StatusCode::CONFLICT, msg.pl, msg.en),
    }
}

async fn check_key(
    State(state): State<AppState>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
) -> Response {
    let Some(room) = state.room(&id) else {
        return no_room();
    };
    match role(&room, &headers) {
        Some(r) => Json(WhoAmI::new(&room, r)).into_response(),
        None => bad_key(),
    }
}

fn admin_room(state: &AppState, id: &str, headers: &HeaderMap) -> Result<Arc<Room>, Response> {
    let room = state.room(id).ok_or_else(no_room)?;
    match role(&room, headers) {
        Some(Role::Admin) => Ok(room),
        Some(_) => Err(error(
            StatusCode::FORBIDDEN,
            "Zaproszeniami zarządza tylko administrator",
            "Only the admin can manage invites",
        )),
        None => Err(bad_key()),
    }
}

async fn list_codes(
    State(state): State<AppState>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
) -> Response {
    match admin_room(&state, &id, &headers) {
        Ok(room) => Json(room.codes.borrow().clone()).into_response(),
        Err(denied) => denied,
    }
}

#[derive(Deserialize)]
struct NewCode {
    #[serde(default)]
    label: String,
    #[serde(default)]
    judge: Option<u64>,
}

async fn create_code(
    State(state): State<AppState>,
    UrlPath(id): UrlPath<String>,
    headers: HeaderMap,
    body: Result<Json<NewCode>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let room = match admin_room(&state, &id, &headers) {
        Ok(r) => r,
        Err(denied) => return denied,
    };
    let NewCode { label, judge } = match body {
        Ok(Json(b)) => b,
        Err(e) => return bad_request(e),
    };
    let label = match judge {
        Some(j) => {
            let name = room
                .debate
                .borrow()
                .jury
                .judges
                .iter()
                .find(|x| x.id == j)
                .map(|x| x.name.clone());
            let Some(name) = name else {
                return error(
                    StatusCode::NOT_FOUND,
                    "Nie ma takiego sędziego",
                    "No such judge",
                );
            };
            if let Some(existing) = room.codes.borrow().iter().find(|c| c.judge == Some(j)) {
                return Json(existing.clone()).into_response();
            }
            name
        }
        None => label.trim().to_owned(),
    };
    if label.chars().count() > MAX_LABEL || label.chars().any(char::is_control) {
        return error(
            StatusCode::BAD_REQUEST,
            format!("Opis: maksymalnie {MAX_LABEL} znaków, bez znaków sterujących"),
            format!("Label: at most {MAX_LABEL} characters, no control characters"),
        );
    }
    let code = loop {
        let c = random_key();
        if !state.key_taken(&c) {
            break c;
        }
    };
    let mut created = None;
    room.codes.send_if_modified(|codes| {
        let full = codes.iter().filter(|c| c.judge.is_none()).count() >= MAX_CODES;
        let duplicate = judge.is_some() && codes.iter().any(|c| c.judge == judge);
        if (judge.is_none() && full) || duplicate {
            return false;
        }
        let entry = AccessCode {
            code,
            label,
            created_at: now_ms(),
            judge,
        };
        created = Some(entry.clone());
        codes.push(entry);
        true
    });
    match created {
        Some(c) => (StatusCode::CREATED, Json(c)).into_response(),
        None if judge.is_some() => error(
            StatusCode::CONFLICT,
            "Ten sędzia ma już kod. Odśwież stronę.",
            "This judge already has a code. Refresh the page.",
        ),
        None => error(
            StatusCode::CONFLICT,
            format!("Maksymalnie {MAX_CODES} kodów. Usuń nieużywane."),
            format!("At most {MAX_CODES} codes. Delete unused ones."),
        ),
    }
}

async fn revoke_code(
    State(state): State<AppState>,
    UrlPath((id, code)): UrlPath<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let room = match admin_room(&state, &id, &headers) {
        Ok(r) => r,
        Err(denied) => return denied,
    };
    let code = normalize_code(&code);
    let removed = room.codes.send_if_modified(|codes| {
        let before = codes.len();
        codes.retain(|c| c.code != code);
        codes.len() != before
    });
    if removed {
        StatusCode::NO_CONTENT.into_response()
    } else {
        error(StatusCode::NOT_FOUND, "Nie ma takiego kodu", "No such code")
    }
}

async fn ws(
    State(state): State<AppState>,
    UrlPath(id): UrlPath<String>,
    upgrade: WebSocketUpgrade,
) -> Response {
    let Some(room) = state.room(&id) else {
        return no_room();
    };
    let Ok(permit) = state.sockets.clone().try_acquire_owned() else {
        return error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Za dużo połączeń",
            "Too many connections",
        );
    };
    let shutdown = state.shutdown.clone();
    upgrade
        .max_message_size(1024)
        .on_upgrade(move |socket| async move {
            stream(socket, room, shutdown).await;
            drop(permit);
        })
}

#[derive(Deserialize)]
struct Hello {
    key: String,
}

async fn stream(mut socket: WebSocket, room: Arc<Room>, mut shutdown: watch::Receiver<bool>) {
    let mut rx = room.debate.subscribe();
    let mut gone = room.gone.subscribe();
    let start = tokio::time::Instant::now() + HEARTBEAT;
    let mut heartbeat = tokio::time::interval_at(start, HEARTBEAT);
    let mut send = true;
    // The panel and judges send their key as the first message to receive
    // cards; the role is checked again on every send so a revoked code stops them.
    let mut key: Option<String> = None;
    loop {
        if send {
            let who = key.as_deref().and_then(|k| role_of(&room, k));
            let json = snapshot_json(&rx.borrow_and_update(), who);
            if socket.send(Message::Text(json.into())).await.is_err() {
                return;
            }
        }
        send = tokio::select! {
            changed = rx.changed() => if changed.is_err() { return } else { true },
            _ = heartbeat.tick() => true,
            _ = gone.changed() => {
                let _ = socket.send(Message::Close(None)).await;
                return;
            }
            _ = shutdown.changed() => {
                let _ = socket.send(Message::Close(None)).await;
                return;
            }
            msg = socket.recv() => match msg {
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => return,
                Some(Ok(Message::Text(text))) if key.is_none() => {
                    key = serde_json::from_str::<Hello>(&text).ok().map(|h| h.key);
                    key.is_some()
                }
                // Pings are answered by axum; nothing else is expected.
                Some(Ok(_)) => false,
            },
        };
    }
}

async fn static_file(uri: Uri) -> Response {
    let path = uri.path().trim_start_matches('/');
    let (path, file) = match Assets::get(path) {
        Some(f) if !path.is_empty() => (path, f),
        _ => match Assets::get("index.html") {
            Some(f) => ("index.html", f),
            None => {
                return error(
                    StatusCode::NOT_FOUND,
                    "Brak zbudowanego frontendu",
                    "Frontend not built",
                );
            }
        },
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let cache = if path.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    (
        [
            (header::CONTENT_TYPE, mime.as_ref().to_owned()),
            (header::CACHE_CONTROL, cache.to_owned()),
        ],
        file.data,
    )
        .into_response()
}

fn lan_ip() -> Option<std::net::IpAddr> {
    // Connecting a UDP socket only selects a route, no packet is sent.
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    socket.local_addr().ok().map(|a| a.ip())
}

#[tokio::main]
async fn main() {
    let addr: SocketAddr = std::env::var("DEBATA_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".into())
        .parse()
        .expect("DEBATA_ADDR musi mieć postać IP:PORT, np. 0.0.0.0:8080");
    let dir = PathBuf::from(std::env::var("DEBATA_DATA").unwrap_or_else(|_| "dane".into()));
    assert!(
        !dir.is_file(),
        "DEBATA_DATA wskazuje plik {}. Od tej wersji to katalog na debaty.",
        dir.display()
    );
    std::fs::create_dir_all(&dir)
        .unwrap_or_else(|e| panic!("Nie można utworzyć {}: {e}", dir.display()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let state = AppState {
        rooms: Arc::default(),
        dir: dir.clone().into(),
        sockets: Arc::new(Semaphore::new(MAX_SOCKETS)),
        shutdown: shutdown_rx.clone(),
        savers: Arc::default(),
        created: Arc::default(),
    };
    let stored = load_all(&dir);
    let count = stored.len();
    for s in stored {
        let room = Room::new(s);
        state
            .rooms
            .write()
            .expect("rooms lock")
            .insert(room.id.to_string(), room.clone());
        state.start_saver(room);
    }
    let sweep = tokio::spawn(sweeper(state.clone(), shutdown_rx));

    let app = Router::new()
        .route("/api/debates", post(create_debate))
        .route("/api/join", post(join))
        .route("/api/d/{id}", get(room_exists).delete(delete_debate))
        .route("/api/d/{id}/action", post(action))
        .route("/api/d/{id}/key", get(check_key))
        .route("/api/d/{id}/codes", get(list_codes).post(create_code))
        .route("/api/d/{id}/codes/{code}", delete(revoke_code))
        .route("/api/d/{id}/ws", any(ws))
        .fallback(static_file)
        .layer(DefaultBodyLimit::max(64 * 1024))
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("Nie można nasłuchiwać na {addr}: {e}"));
    let host = if addr.ip().is_unspecified() {
        lan_ip().map_or_else(|| "localhost".to_owned(), |ip| ip.to_string())
    } else {
        addr.ip().to_string()
    };
    println!("Debata oksfordzka działa: http://{host}:{}", addr.port());
    println!("  Debaty zapisane w {} ({count} wczytanych)", dir.display());

    axum::serve(listener, app)
        .with_graceful_shutdown(async move {
            // SIGTERM is what systemd and container runtimes send; as PID 1 in a
            // container it would otherwise be ignored, and debates not yet saved lost.
            let mut term =
                tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                    .expect("SIGTERM handler");
            tokio::select! {
                _ = tokio::signal::ctrl_c() => {}
                _ = term.recv() => {}
            }
            let _ = shutdown_tx.send(true);
        })
        .await
        .expect("serwer HTTP");

    // Each saver writes its debate one last time on shutdown.
    let _ = sweep.await;
    let mut savers = std::mem::take(&mut *state.savers.lock().expect("savers lock"));
    while savers.join_next().await.is_some() {}
    println!("Zatrzymano, stan zapisany.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_debates_expire_sooner() {
        let day = BLANK_ROOM_TTL_MS;
        let room = |debate| {
            Room::new(Stored {
                id: "AAAAAAAA".into(),
                key: "K".into(),
                codes: Vec::new(),
                debate,
                updated_at: 0,
            })
        };
        for lang in [Lang::Pl, Lang::En] {
            let untouched = room(Debate::new(lang));
            assert!(!expired(&untouched, day));
            assert!(expired(&untouched, day + 1), "{lang:?}");
        }
        let mut used = Debate::default();
        used.apply(Action::DecideSides, 0).unwrap();
        let used = room(used);
        assert!(!expired(&used, day + 1));
        assert!(expired(&used, ROOM_TTL_MS + 1));
    }

    #[test]
    fn create_body_is_optional() {
        assert_eq!(new_debate_language(b"").unwrap(), Lang::Pl);
        assert_eq!(new_debate_language(b" \n").unwrap(), Lang::Pl);
        assert_eq!(new_debate_language(b"{}").unwrap(), Lang::Pl);
        let en = br#"{"language":"en"}"#;
        assert_eq!(new_debate_language(en).unwrap(), Lang::En);
        assert!(new_debate_language(br#"{"language":"de"}"#).is_err());
    }

    fn room_with_judges() -> Arc<Room> {
        let mut debate = Debate::default();
        for name in ["Anna", "Jan"] {
            debate
                .apply(
                    Action::SaveJudge {
                        id: None,
                        name: name.into(),
                    },
                    0,
                )
                .unwrap();
        }
        let ids: Vec<u64> = debate.jury.judges.iter().map(|j| j.id).collect();
        let code = |code: &str, judge| AccessCode {
            code: code.into(),
            label: String::new(),
            created_at: 0,
            judge,
        };
        Room::new(Stored {
            id: "ROOM2345".into(),
            key: "ADMINKEY99".into(),
            codes: vec![code("MARSHAL234", None), code("JUDGEAAAAA", Some(ids[0]))],
            debate,
            updated_at: 0,
        })
    }

    #[test]
    fn codes_map_to_roles() {
        let room = room_with_judges();
        let anna = room.debate.borrow().jury.judges[0].id;
        assert_eq!(role_of(&room, "adminkey99"), Some(Role::Admin));
        assert_eq!(role_of(&room, "MARSH-AL234"), Some(Role::Marshal));
        assert_eq!(role_of(&room, "JUDGE-AAAAA"), Some(Role::Judge(anna)));
        assert_eq!(role_of(&room, "NOPE"), None);
    }

    #[test]
    fn judge_may_only_fill_own_card() {
        let me = Role::Judge(7);
        let score = |judge| Action::ScoreTeam {
            judge,
            side: 0,
            category: 0,
            value: Some(5),
        };
        assert!(allowed(me, &score(7)));
        assert!(!allowed(me, &score(8)));
        assert!(allowed(
            me,
            &Action::SetJudgeWinner {
                judge: 7,
                side: Some(1)
            }
        ));
        assert!(!allowed(me, &Action::Start));
        assert!(!allowed(me, &Action::ResetDebate));
        assert!(!allowed(
            me,
            &Action::SaveJudge {
                id: Some(7),
                name: "X".into()
            }
        ));
        assert!(!allowed(
            me,
            &Action::SetJuryMode {
                mode: jury::JuryMode::Advanced
            }
        ));
        assert!(allowed(Role::Marshal, &Action::ResetDebate));
    }

    #[test]
    fn snapshot_shows_each_role_what_it_may_see() {
        let room = room_with_judges();
        let debate = room.debate.borrow();
        let anna = debate.jury.judges[0].id;
        let parse = |role| {
            serde_json::from_str::<serde_json::Value>(&snapshot_json(&debate, role)).unwrap()
        };

        let public = parse(None);
        assert!(public.get("jury").is_none());
        assert!(public["juryResult"].is_null());

        let judge = parse(Some(Role::Judge(anna)));
        let judges = judge["jury"]["judges"].as_array().unwrap();
        assert_eq!(judges.len(), 1);
        assert_eq!(judges[0]["name"], "Anna");
        assert!(judge["juryResult"].is_null());

        let panel = parse(Some(Role::Marshal));
        assert_eq!(panel["jury"]["judges"].as_array().unwrap().len(), 2);
        assert!(panel["juryResult"].is_object());
    }

    #[test]
    fn room_ids_are_checked() {
        assert!(valid_room_id("AB23CD45"));
        assert!(!valid_room_id("../etc/x"));
        assert!(!valid_room_id("ab23cd45"));
        assert!(valid_room_id(&random_id(ROOM_ID_LEN)));
    }

    #[tokio::test]
    async fn saver_catches_a_change_sent_right_after_spawn() {
        let dir = std::env::temp_dir().join(format!("debata-test-{}", random_id(8)));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ROOM.json");
        let room = Room::new(Stored {
            id: "AB23CD45".into(),
            key: random_key(),
            codes: Vec::new(),
            debate: Debate::default(),
            updated_at: 0,
        });
        let (_stop, shutdown) = watch::channel(false);
        let task = tokio::spawn(saver(room.clone(), path.clone(), shutdown));
        room.codes.send_modify(|_| {});
        let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
        while !path.exists() && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let saved = path.exists();
        task.abort();
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(saved);
    }
}
