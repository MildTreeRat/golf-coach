//! What golfers asked the lab to find: one [`GearRequest`] per file, `<request_id>.json`, with its
//! photo beside it as `<request_id>.<extension>`. [M45 P4]
//!
//! D6 and the M45 plan's C17: a golfer who cannot find a club set, a bag or a ball in the database
//! asks from the phone, the request rides the next export, and the lab answers it with a finding.
//! **One request reads the same in every folder it passes through** (P3's finding 4), the phone's
//! `<data root>/gear/requests/`, the lab's `data/processed/gear/requests/` and the committed
//! `gear/requests/`, so this store takes the folder itself and not a data root: [`REQUESTS_DIR`]
//! is where the folder sits under a data root, and the committed tree is the repo root's.
//! **No Python twin**, as `contracts::gear` has none.
//!
//! # The store mints the id
//!
//! A request is an event, so its id is not derived from what it asks for as a finding's is (P3's
//! finding 5): two golfers asking for one club, or one golfer asking twice, are two requests. The
//! id is `<YYYYMMDD>-<HHMMSS>-<player>` in UTC, `-2` and on when that second is taken (the crate's
//! `minted_id`), which lists a folder oldest first by name and keeps two phones' requests apart at
//! the lab.
//!
//! # The photo is copied, and written first
//!
//! The caller passes the photo's path (M38's rule 9: Dart passes a path, unparsed), and the store
//! **copies** it beside the request, since the original belongs to whatever picked it. The request
//! is checked whole before anything is written, the photo is written next, and the request last,
//! each renamed into place: a submit cut off leaves a photo no request names, never a request
//! naming a photo that is not there.
//!
//! # The lock
//!
//! An id's check and its file's write are one step under a static lock, as `gear_store`'s writes
//! are and for the same reason, so two submits in one second cannot mint one id.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use contracts::gear::{Finding, GearKind, GearRequest};
use contracts::{Timestamp, Validate};

use crate::StoreError;

/// Where the requests folder sits under a data root (C17): `<Documents>/processed/gear/requests`
/// on the phone, `data/processed/gear/requests` at the lab.
pub const REQUESTS_DIR: &str = "gear/requests";

/// One write here at a time, in this process (the module doc's "The lock").
static WRITING: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a golfer asks for, as they typed it: a [`GearRequest`] before the store gives it an id, a
/// time and a photo's name.
#[derive(Debug, Clone, PartialEq)]
pub struct NewRequest {
    pub player_id: String,
    pub kind: GearKind,
    pub make: String,
    pub model: String,
    pub model_year: Option<i64>,
    pub notes: String,
}

/// A folder of requests.
#[derive(Debug, Clone)]
pub struct RequestStore {
    dir: PathBuf,
}

impl RequestStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        RequestStore { dir: dir.into() }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// `<dir>/<request_id>.json`, the id taken as given.
    pub fn path_for(&self, request_id: &str) -> PathBuf {
        self.dir.join(format!("{request_id}.json"))
    }

    /// The request's photo, if it came with one.
    pub fn photo_path(&self, request: &GearRequest) -> Option<PathBuf> {
        request.photo.as_ref().map(|photo| self.dir.join(photo))
    }

    /// Keep a new request, stamped `now`, with a copy of the photo at `photo` beside it, and answer
    /// it as kept. A request the contract refuses (one that asks for nothing, say) is
    /// [`StoreError::Invalid`] and nothing is written; so is a photo with no extension to keep it
    /// by, as [`StoreError::Refused`]. The extension is kept lowercased.
    pub fn submit(
        &self,
        asked: &NewRequest,
        photo: Option<&Path>,
        now: Timestamp,
    ) -> Result<GearRequest, StoreError> {
        let extension = photo.map(photo_extension).transpose()?;
        let _one = one_at_a_time();
        let request_id = crate::minted_id(now, &asked.player_id, |id| self.path_for(id).exists());
        let request = GearRequest {
            photo: extension.map(|extension| format!("{request_id}.{extension}")),
            request_id,
            player_id: asked.player_id.clone(),
            kind: asked.kind,
            make: asked.make.clone(),
            model: asked.model.clone(),
            model_year: asked.model_year,
            notes: asked.notes.clone(),
            requested_at: now,
            answered_by: None,
        };
        request.validate().map_err(StoreError::Invalid)?;
        fs::create_dir_all(&self.dir)?;
        if let (Some(source), Some(target)) = (photo, self.photo_path(&request)) {
            let mut tmp = target.clone().into_os_string();
            tmp.push(".tmp");
            fs::copy(source, &tmp)?;
            fs::rename(&tmp, &target)?;
        }
        crate::write_atomically(&request, &self.path_for(&request.request_id))?;
        Ok(request)
    }

    /// One request, or `None` if there is none by that id or its file does not read. Tolerant, for
    /// the screen; [`Self::read`] tells the two apart.
    pub fn get(&self, request_id: &str) -> Option<GearRequest> {
        self.read(request_id).ok().flatten()
    }

    /// One request, telling "no such request" (`Ok(None)`) from a file that does not read
    /// ([`StoreError::Unreadable`]) or holds another request ([`StoreError::Refused`]): a request's
    /// file is its id, as a finding's is.
    pub fn read(&self, request_id: &str) -> Result<Option<GearRequest>, StoreError> {
        let path = self.path_for(request_id);
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let request: GearRequest =
            serde_json::from_slice(&bytes).map_err(|error| StoreError::Unreadable {
                path: path.clone(),
                reason: error.to_string(),
            })?;
        if request.request_id != request_id {
            return Err(StoreError::Refused(format!(
                "{} holds request {:?}, whose file is {:?}",
                path.display(),
                request.request_id,
                format!("{}.json", request.request_id)
            )));
        }
        Ok(Some(request))
    }

    /// Every request in the folder, oldest first (by `requested_at`, then id). A file that does not
    /// read, or holds another request, is passed over, as `GolferStore::list_all` passes over an
    /// unreadable golfer.
    pub fn list_all(&self) -> Vec<GearRequest> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut ids: Vec<String> = entries
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| !name.starts_with('.'))
            .filter_map(|name| name.strip_suffix(".json").map(str::to_string))
            .collect();
        ids.sort();
        let mut requests: Vec<GearRequest> = ids.iter().filter_map(|id| self.get(id)).collect();
        requests.sort_by_key(|request| (request.requested_at, request.request_id.clone()));
        requests
    }

    /// Record the finding that answers a request, which must be of the kind it asked for. The same
    /// answer again writes nothing. **Another answer replaces the first**: an answer found wrong at
    /// the lab is corrected, and the finding it named stays in the tree.
    pub fn answer(&self, request_id: &str, finding: &Finding) -> Result<GearRequest, StoreError> {
        let _one = one_at_a_time();
        let Some(request) = self.read(request_id)? else {
            return Err(StoreError::Refused(format!(
                "there is no request {request_id:?} in {}",
                self.dir.display()
            )));
        };
        if request.kind != finding.kind {
            return Err(StoreError::Refused(format!(
                "{request_id:?} asks for a {}, and {:?} is a {} finding",
                request.kind, finding.finding_id, finding.kind
            )));
        }
        if request.answered_by.as_deref() == Some(finding.finding_id.as_str()) {
            return Ok(request);
        }
        let answered = GearRequest {
            answered_by: Some(finding.finding_id.clone()),
            ..request
        };
        answered.validate().map_err(StoreError::Invalid)?;
        crate::write_atomically(&answered, &self.path_for(request_id))?;
        Ok(answered)
    }
}

/// The photo's extension, lowercased, which the contract holds to ASCII letters and digits.
fn photo_extension(photo: &Path) -> Result<String, StoreError> {
    photo
        .extension()
        .and_then(OsStr::to_str)
        .filter(|extension| {
            !extension.is_empty() && extension.bytes().all(|b| b.is_ascii_alphanumeric())
        })
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| {
            StoreError::Refused(format!(
                "{} has no extension of letters and digits to keep the photo by",
                photo.display()
            ))
        })
}
