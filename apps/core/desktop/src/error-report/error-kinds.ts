// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * The kinds that a report may say. The name of an error is free text, so any other one stays out; the
 * name of a class of our own is added here.
 */
export const ERROR_KINDS: ReadonlySet<string> = new Set([
  // The language (ECMAScript).
  "Error",
  "AggregateError",
  "EvalError",
  "RangeError",
  "ReferenceError",
  "SuppressedError",
  "SyntaxError",
  "TypeError",
  "URIError",
  // WebAssembly.
  "CompileError",
  "LinkError",
  "RuntimeError",
  // `DOMException` (Web IDL), without the deprecated ones. `SyntaxError` is above.
  "HierarchyRequestError",
  "WrongDocumentError",
  "InvalidCharacterError",
  "NoModificationAllowedError",
  "NotFoundError",
  "NotSupportedError",
  "InUseAttributeError",
  "InvalidStateError",
  "InvalidModificationError",
  "NamespaceError",
  "SecurityError",
  "NetworkError",
  "AbortError",
  "TimeoutError",
  "InvalidNodeTypeError",
  "DataCloneError",
  "EncodingError",
  "NotReadableError",
  "UnknownError",
  "ConstraintError",
  "DataError",
  "TransactionInactiveError",
  "ReadOnlyError",
  "VersionError",
  "OperationError",
  "NotAllowedError",
  "OptOutError",
  // Deprecated as one of those names, and now an interface of its own (Web IDL).
  "QuotaExceededError",
]);
