"""Phase orchestration for the inactive Program12 task pilot."""
from __future__ import annotations

from contextlib import ExitStack
from pathlib import Path

from .pilot_provenance import CHECKPOINT


PRELUDES = ("east-bomb", "south-bomb")
PRIMITIVE_LIMIT = 8192
PHASE_COUNTERS = ("macroSelections", "deliveredTransitions", "reservations",
                  "primitiveExchanges", "nativeRunningUpdates")


def evaluation_outcomes(phase: dict) -> tuple[bool | None, ...]:
    runs = phase["runs"]
    if tuple(run["preludeId"] for run in runs) != PRELUDES:
        raise ValueError("evaluation did not record both ordered preludes")
    outcomes = []
    for run in runs:
        if run["nativeFinalized"] is not True:
            raise ValueError("evaluation child did not finalize")
        if run["censored"] is True:
            outcomes.append(None)
        elif type(run["taskSucceeded"]) is bool:
            outcomes.append(run["taskSucceeded"])
        else:
            raise ValueError("evaluation task outcome is missing")
    return tuple(outcomes)


def outcome(baseline: dict, post: dict | None) -> str:
    before = evaluation_outcomes(baseline)
    if all(value is True for value in before):
        return "baselineSaturated"
    if None in before:
        return "baselineCensored"
    if post is None:
        return "incomplete"
    after = evaluation_outcomes(post)
    if all(value is True for value in after):
        return "positive"
    return "noSignal"


def phase_totals(report: dict) -> dict:
    totals = dict.fromkeys(PHASE_COUNTERS, 0)
    for name in ("baseline", "post"):
        phase = report[name]
        if phase is not None:
            for counter in PHASE_COUNTERS:
                totals[counter] += phase["accounting"][counter]
    collection = report["collection"]
    if collection is not None:
        counters = collection["counters"]
        totals["macroSelections"] += counters["macroSelections"]
        totals["deliveredTransitions"] += counters["transitionsDelivered"]
    for counter in PHASE_COUNTERS[2:]:
        totals[counter] += report["trainingNative"][counter]
    return totals


def run_phases(learner, evaluate, training_accounting, budget, staging: Path) -> dict:
    """Run one lifecycle. A staged checkpoint still requires parent acceptance."""
    report = {
        "schemaVersion": 1,
        "complete": False,
        "status": "incomplete",
        "baseline": None,
        "collection": None,
        "trainingNative": None,
        "post": None,
        "accounting": None,
        "checkpointStaged": False,
        "failures": [],
    }

    def close_training() -> None:
        try:
            learner.close()
        except Exception as error:
            report["failures"].append(f"training cleanup failed: {error!r}")

    try:
        with ExitStack() as training_lifetime:
            training_lifetime.callback(close_training)
            report["baseline"] = evaluate(learner.predict)
            if report["baseline"]["complete"] is not True:
                raise RuntimeError("baseline evaluation incomplete")
            status = outcome(report["baseline"], None)
            if status == "incomplete":
                try:
                    learner.run()
                finally:
                    report["collection"] = learner.report()
                if report["collection"]["complete"] is not True:
                    raise RuntimeError("training collection incomplete")

        report["trainingNative"] = training_accounting()
        if report["failures"] or report["trainingNative"]["allChildrenFinalized"] is not True:
            raise RuntimeError("training native finalization incomplete")
        if report["collection"] is not None:
            report["post"] = evaluate(learner.predict)
            if report["post"]["complete"] is not True:
                raise RuntimeError("post-training evaluation incomplete")
            status = outcome(report["baseline"], report["post"])

        report["accounting"] = phase_totals(report)
        if report["accounting"]["reservations"] != budget.samples:
            raise RuntimeError("shared primitive accounting diverged")
        if status == "positive":
            if not budget.time_available():
                raise RuntimeError("insufficient time to stage the checkpoint")
            staging.mkdir()
            learner.write_checkpoint(staging / CHECKPOINT)
            report["checkpointStaged"] = True
        report["status"] = status
        report["complete"] = True
    except Exception as error:
        report["failures"].append(repr(error))
    finally:
        if report["trainingNative"] is None:
            report["trainingNative"] = training_accounting()
        if report["accounting"] is None:
            report["accounting"] = phase_totals(report)
        report["accounting"]["budgetSamples"] = budget.samples
    return report


def assemble_native_pilot(binary: Path, provenance: Path, budget, *, on_progress=None):
    """Assemble the deferred engines and collection adapter for a reviewed launch."""
    from stable_baselines3.common.vec_env import DummyVecEnv

    from .alternating_task import AlternatingOwnedBombTaskEnv
    from .native_task_factory import NativeOwnedBombTaskFactory
    from .pilot_collection import PilotCollection
    from .pilot_evaluation import evaluate_preludes

    evaluation = NativeOwnedBombTaskFactory.for_development(binary, provenance, budget)
    training = NativeOwnedBombTaskFactory(binary, provenance, budget)
    vector = DummyVecEnv([lambda: AlternatingOwnedBombTaskEnv(training)])
    try:
        learner = PilotCollection(vector, budget, training.accounting, on_progress=on_progress)
    except BaseException:
        vector.close()
        raise

    def evaluate(predict):
        return evaluate_preludes(evaluation, predict)

    return learner, evaluate, training.accounting
