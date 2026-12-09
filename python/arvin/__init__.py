"""arvin, the staged kill switch for agent runs with a Rust core.

This package is the thin Python face of the arvin library.
Each state operation calls the library and returns the facts
the command line reports, as plain dictionaries where the facts
carry names, and a refusal from the switch raises a subclass
of ArvinError carrying the same message text the command line
prints. The package also carries the model constants
MODEL_NAME, LEGACY_MODEL_NAME, and JUDGE_MODELS and the three
pure codec functions detect_provider, format_provider_request,
and normalize_provider_reply of DM-24, which translate between
the canonical DM-21 payload and a provider's wire form and
report no command line facts. An argument of the wrong Python
type raises TypeError instead, a boolean where a number belongs
among them, as Python convention holds, except judge_args and
fixture on stage_with_model, whose structured shapes answer
InvalidRequestError.
InvalidNameError covers a run id in the wrong shape,
InvalidRequestError a request value that is not usable,
NotFoundError a run missing from the state file, RefusalError
a standing state that refuses the operation, CorruptError a
state file that cannot be read as recorded, and FailureError
a failure of the machine under the state file, mirroring the
error classes of the library itself.

Every state operation except log and runs takes the current
instant as ISO 8601 text the library parses, exactly as the
library takes it, and no call reads a clock of its own. The
register call returns the stored facts of the run it opens,
the prove call records the proof and returns nothing, the stage
call returns the stage name and its reasons and the record
the evaluation appended, standing null where it appended
none, the stage_with_model call returns the same report for
an evaluation that consulted a model, the spend call returns
the accumulated spend, the pull call returns the stage name,
the runs call returns the standing summaries of every run in
registration order, and the log call returns the decision
records with every field they stand in the state file with,
the model fields among them, carried exactly as they stand in
the file, null in every record the deterministic operations
write and populated on the stage record of a consultation,
and the ancestry field standing at its literal on a certified
streak step down and at null on every other record.
"""

from ._arvin import (
    JUDGE_MODELS,
    LEGACY_MODEL_NAME,
    MODEL_NAME,
    ArvinError,
    CorruptError,
    FailureError,
    InvalidNameError,
    InvalidRequestError,
    NotFoundError,
    RefusalError,
    detect_provider,
    explain_state,
    format_provider_request,
    log,
    normalize_provider_reply,
    prove,
    pull,
    register,
    runs,
    spend,
    stage,
    stage_with_model,
    validate_state,
)

__all__ = [
    "ArvinError",
    "CorruptError",
    "FailureError",
    "InvalidNameError",
    "InvalidRequestError",
    "JUDGE_MODELS",
    "LEGACY_MODEL_NAME",
    "MODEL_NAME",
    "NotFoundError",
    "RefusalError",
    "__version__",
    "detect_provider",
    "explain_state",
    "format_provider_request",
    "log",
    "normalize_provider_reply",
    "prove",
    "pull",
    "register",
    "runs",
    "spend",
    "stage",
    "stage_with_model",
    "validate_state",
]

__version__ = "0.4.0"
