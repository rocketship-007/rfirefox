/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/. */

#include "nsMacShellService.h"

#include "mozilla/ErrorResult.h"
#include "mozilla/dom/Promise.h"
#include "nsCOMPtr.h"
#include "nsIComponentManager.h"
#include "nsIComponentRegistrar.h"
#include "nsIFile.h"
#include "nsIServiceManager.h"
#include "nsIObserverService.h"
#include "nsString.h"
#include "nsTArray.h"
#include "nsURLHelper.h"

#include "js/TypeDecls.h"

// IIDs for the interfaces we implement
static const nsIID kISupportsIID = { 0x00000000, 0x0000, 0x0000,
                                     { 0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46 } };
static const nsIID kIShellServiceIID = { 0x2d1a95e4, 0x5bd8, 0x4eeb,
                                         { 0xb0, 0xa8, 0xc1, 0x45, 0x5f, 0xd2, 0xa3, 0x57 } };
static const nsIID kIMacShellServiceIID = { 0x6732dbda, 0x8f80, 0x4221,
                                            { 0x84, 0x01, 0xac, 0x94, 0x32, 0x8f, 0xa5, 0x25 } };

// Rust FFI bridge declarations. These functions are implemented in
// browser/components/shell/rust/shell_service/src/macos/ffi_bridge.rs and
// handle all ShellService business logic. This C++ file is a thin XPCOM
// adapter that converts between XPCOM types and C types for the Rust FFI.
extern "C" {

// Service lifecycle
void rust_shell_service_init();

// nsIShellService methods
uint32_t rust_is_default_browser(bool* aIsDefaultBrowser);
uint32_t rust_set_default_browser();
uint32_t rust_get_application_path(char** out_path);
void rust_string_free(char* s);
uint32_t rust_open_desktop_preferences();
uint32_t rust_open_security_preferences(const char* pane_id);
uint32_t rust_set_desktop_background_file(const char* file_path);

// nsIMacShellService methods
uint32_t rust_is_default_browser_for_scheme(const char* scheme, bool* aIsDefault);
uint32_t rust_set_as_default_handler_for(const char* extOrProtocol, bool* aResult);
uint32_t rust_is_default_handler_for(const char* extOrProtocol, bool* aResult);
uint32_t rust_is_default_handler_a_web_browser_for(const char* extOrProtocol, bool* aResult);
uint32_t rust_enable_launch_on_login(bool* aResult);
uint32_t rust_disable_launch_on_login(bool* aResult);
uint32_t rust_get_launch_on_login_enabled(bool* aResult);
uint32_t rust_get_available_applications_for_protocol(
    const char* protocol, uint32_t* result_count, char*** result_data);
void rust_applications_free(char** result_data, uint32_t count);
uint32_t rust_open_url(const char* url);
uint32_t rust_can_set_as_default_handler(bool* aResult);
}

nsMacShellService::nsMacShellService() {
  // Initialize the Rust shell service on first construction.
  rust_shell_service_init();
}

nsMacShellService::~nsMacShellService() = default;

NS_IMETHODIMP_(MozExternalRefCountType)
nsMacShellService::AddRef() {
  return nsShellService::AddRef();
}

NS_IMETHODIMP_(MozExternalRefCountType)
nsMacShellService::Release() {
  return nsShellService::Release();
}

NS_IMETHODIMP
nsMacShellService::QueryInterface(REFNSIID aIID, void** aResult) {
  if (!aResult) {
    return NS_ERROR_INVALID_ARG;
  }
  *aResult = nullptr;

  if (aIID.Equals(kISupportsIID)) {
    AddRef();
    *aResult = static_cast<nsISupports*>(static_cast<nsShellService*>(this));
    return NS_OK;
  }
  if (aIID.Equals(kIShellServiceIID)) {
    AddRef();
    *aResult = static_cast<nsIShellService*>(this);
    return NS_OK;
  }
  if (aIID.Equals(kIMacShellServiceIID)) {
    AddRef();
    *aResult = static_cast<nsIMacShellService*>(this);
    return NS_OK;
  }
  // Delegate to base class for other interfaces (e.g. nsIToolkitShellService)
  return nsShellService::QueryInterface(aIID, aResult);
}

NS_IMETHODIMP
nsMacShellService::IsDefaultBrowser(bool aForAllTypes,
                                    bool* aIsDefaultBrowser) {
  return static_cast<nsresult>(rust_is_default_browser(aIsDefaultBrowser));
}

NS_IMETHODIMP
nsMacShellService::IsDefaultBrowserAsync(bool aForAllTypes, JSContext* aContext,
                                         mozilla::dom::Promise** _retval) {
  mozilla::ErrorResult rv;
  RefPtr<mozilla::dom::Promise> promise =
      mozilla::dom::Promise::Create(xpc::CurrentNativeGlobal(aContext), rv);
  if (rv.Failed()) [[unlikely]] {
    return rv.StealNSResult();
  }

  bool isDefaultBrowser;
  nsresult result =
      static_cast<nsresult>(rust_is_default_browser(&isDefaultBrowser));
  if (NS_FAILED(result)) {
    promise->MaybeReject(result);
  } else {
    if (isDefaultBrowser) {
      promise->MaybeResolve(true);
    } else {
      promise->MaybeResolve(false);
    }
  }

  promise.forget(_retval);
  return NS_OK;
}

NS_IMETHODIMP
nsMacShellService::SetDefaultBrowser(bool aForAllUsers) {
  return static_cast<nsresult>(rust_set_default_browser());
}

NS_IMETHODIMP
nsMacShellService::SetDesktopBackgroundFile(nsIFile* aFile, int32_t aPosition) {
  (void)aPosition;

  // Notify observers of desktop background change.
  nsCOMPtr<nsIObserverService> os(
      do_GetService("@mozilla.org/observer-service;1"));
  if (os) {
    os->NotifyObservers(nullptr, "shell:desktop-background-changed", nullptr);
  }

  // Get the file path from nsIFile.
  nsAutoString filePath;
  if (aFile) {
    aFile->GetPath(filePath);
  }

  // Convert nsAString (UTF-16) to UTF-8 C string for Rust FFI.
  nsCString filePathUTF8;
  CopyUTF16toUTF8(filePath, filePathUTF8);

  return static_cast<nsresult>(
      rust_set_desktop_background_file(filePathUTF8.get()));
}

NS_IMETHODIMP
nsMacShellService::GetDesktopBackgroundColor(uint32_t* aColor) {
  (void)aColor;
  return NS_ERROR_NOT_IMPLEMENTED;
}

NS_IMETHODIMP
nsMacShellService::SetDesktopBackgroundColor(uint32_t aColor) {
  (void)aColor;
  return NS_ERROR_NOT_IMPLEMENTED;
}

NS_IMETHODIMP
nsMacShellService::ShowDesktopPreferences() {
  return static_cast<nsresult>(rust_open_desktop_preferences());
}

NS_IMETHODIMP
nsMacShellService::ShowSecurityPreferences(const nsACString& aPaneID) {
  nsCString paneIDCString(aPaneID);
  return static_cast<nsresult>(
      rust_open_security_preferences(paneIDCString.get()));
}

NS_IMETHODIMP
nsMacShellService::GetAvailableApplicationsForProtocol(
    const nsACString& protocol, nsTArray<nsTArray<nsString>>& aHandlerPaths) {
  aHandlerPaths.Clear();

  // Convert nsACString to null-terminated C string
  nsCString protocolCString;
  protocolCString.Append(protocol.BeginReading(), protocol.Length());
  const char* protocolCStr = protocolCString.get();

  uint32_t count = 0;
  char** data = nullptr;
  nsresult rv = static_cast<nsresult>(
      rust_get_available_applications_for_protocol(
          protocolCStr, &count, &data));

  if (NS_FAILED(rv)) {
    return rv;
  }

  if (count == 0 || !data) {
    return NS_OK;
  }

  // Each entry is [displayName\0, path\0]. Convert to nsTArray<nsString>.
  for (uint32_t i = 0; i < count; i++) {
    char* nameCStr = data[i * 2];
    char* pathCStr = data[i * 2 + 1];

    if (!nameCStr || !pathCStr) {
      continue;
    }

    // Convert UTF-8 C strings to nsString (UTF-16)
    nsAutoString nameString = NS_ConvertUTF8toUTF16(nameCStr);
    nsAutoString pathString = NS_ConvertUTF8toUTF16(pathCStr);

    nsTArray<nsString> handlerPath;
    handlerPath.AppendElement(nameString);
    handlerPath.AppendElement(pathString);

    aHandlerPaths.AppendElement(std::move(handlerPath));
  }

  rust_applications_free(data, count);
  return NS_OK;
}

NS_IMETHODIMP
nsMacShellService::GetCanSetAsDefaultHandler(bool* aResult) {
  return static_cast<nsresult>(rust_can_set_as_default_handler(aResult));
}

NS_IMETHODIMP
nsMacShellService::SetAsDefaultHandlerFor(
    const nsAString& aFileExtensionOrProtocol, JSContext* aCx,
    mozilla::dom::Promise** aPromise) {
  mozilla::ErrorResult rv;
  RefPtr<mozilla::dom::Promise> promise =
      mozilla::dom::Promise::Create(xpc::CurrentNativeGlobal(aCx), rv);
  if (rv.Failed()) [[unlikely]] {
    return rv.StealNSResult();
  }

  // Convert nsAString (UTF-16) to UTF-8 C string for Rust FFI.
  nsCString extOrProtocolCString;
  CopyUTF16toUTF8(aFileExtensionOrProtocol, extOrProtocolCString);

  bool result = false;
  nsresult rv2 = static_cast<nsresult>(
      rust_set_as_default_handler_for(
          extOrProtocolCString.get(), &result));

  if (NS_FAILED(rv2)) {
    promise->MaybeReject(rv2);
  } else {
    if (result) {
      promise->MaybeResolve(true);
    } else {
      promise->MaybeResolve(false);
    }
  }

  promise.forget(aPromise);
  return NS_OK;
}

NS_IMETHODIMP
nsMacShellService::IsDefaultHandlerFor(
    const nsAString& aFileExtensionOrProtocol, bool* aResult) {
  nsCString extOrProtocolCString;
  CopyUTF16toUTF8(aFileExtensionOrProtocol, extOrProtocolCString);
  return static_cast<nsresult>(
      rust_is_default_handler_for(extOrProtocolCString.get(), aResult));
}

NS_IMETHODIMP
nsMacShellService::IsDefaultHandlerAWebBrowserFor(
    const nsAString& aFileExtensionOrProtocol, bool* aResult) {
  nsCString extOrProtocolCString;
  CopyUTF16toUTF8(aFileExtensionOrProtocol, extOrProtocolCString);
  return static_cast<nsresult>(
      rust_is_default_handler_a_web_browser_for(
          extOrProtocolCString.get(), aResult));
}

NS_IMETHODIMP
nsMacShellService::EnableLaunchOnLogin(bool* aResult) {
  return static_cast<nsresult>(rust_enable_launch_on_login(aResult));
}

NS_IMETHODIMP
nsMacShellService::DisableLaunchOnLogin(bool* aResult) {
  return static_cast<nsresult>(rust_disable_launch_on_login(aResult));
}

NS_IMETHODIMP
nsMacShellService::GetLaunchOnLoginEnabled(bool* aResult) {
  return static_cast<nsresult>(rust_get_launch_on_login_enabled(aResult));
}
