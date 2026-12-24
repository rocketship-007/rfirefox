// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! macOS protocol handler registration (stub).

use crate::common::{ShellError, types::ProtocolRegistration};
use crate::macos::shell_service::MacOSShellService;

impl MacOSShellService {
    pub(super) fn register_standard_protocols(&self) -> Result<(), ShellError> {
        Ok(())
    }

    pub(super) fn unregister_standard_protocols(&self) -> Result<(), ShellError> {
        Ok(())
    }

    pub(super) fn register_protocol_inner(&self, _registration: &ProtocolRegistration) -> Result<(), ShellError> {
        Ok(())
    }

    pub(super) fn unregister_protocol_inner(&self, _protocol: &str) -> Result<(), ShellError> {
        Ok(())
    }

    pub(super) fn open_url_inner(&self, _url: &str) -> Result<(), ShellError> {
        Err(ShellError::UnsupportedOperation)
    }
}
