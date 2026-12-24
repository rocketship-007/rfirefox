// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! macOS default browser detection and registration (stub).

use crate::common::ShellError;
use crate::macos::shell_service::MacOSShellService;

impl MacOSShellService {
    pub(super) fn check_default_browser_modern(&self) -> Result<bool, ShellError> {
        Ok(false)
    }

    pub(super) fn register_as_default_browser_modern(&self, _claim_all: bool) -> Result<(), ShellError> {
        Ok(())
    }
}
