use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

/// An asynchronous file dialog request for non-blocking hosts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileDialogRequest {
    Open { purpose: String, extensions: Vec<String> },
    Save { purpose: String, default: PathBuf },
    Folder { default: PathBuf },
}

/// The host's answer to a [`FileDialogRequest`]: picked path, `Ok(None)` on cancel, or an error.
pub type FileDialogAnswer = Result<Option<PathBuf>, String>;

/// Host services (file dialogs) injected by the app; absent in tests and on the web. They return
/// paths as picked: the caller converts one to text where a command takes it ([`crate::dialogs::unicode`]).
#[derive(Default)]
pub struct Services {
    /// Optional identity of the embedding application; upstream contributor credits are retained.
    pub branding: Option<crate::Branding>,
    pub pick_open: Option<Box<dyn Fn(&str, &[&str]) -> Option<PathBuf>>>,
    /// The purpose and the file to start from.
    pub pick_save: Option<Box<dyn Fn(&str, &Path) -> Option<PathBuf>>>,
    /// The folder to start in.
    pub pick_folder: Option<Box<dyn Fn(&Path) -> Option<PathBuf>>>,
    /// Non-blocking host file dialog (returns a receiver polled per frame; preferred over
    /// `pick_open` / `pick_save` / `pick_folder` when set).
    pub file_dialog: Option<Box<dyn Fn(FileDialogRequest) -> Receiver<FileDialogAnswer>>>,
}

impl Services {
    pub(crate) fn can_pick_open(&self) -> bool {
        self.file_dialog.is_some() || self.pick_open.is_some()
    }

    pub(crate) fn can_pick_save(&self) -> bool {
        self.file_dialog.is_some() || self.pick_save.is_some()
    }

    pub(crate) fn can_pick_folder(&self) -> bool {
        self.file_dialog.is_some() || self.pick_folder.is_some()
    }
}
