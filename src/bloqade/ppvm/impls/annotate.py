from kirin import interp

from bloqade.decoders.dialects import annotate

from .._interp import GeneralizedTableauInterpreter


@annotate.dialect.register(key="generalized_tableau")
class AnnotateMethods(interp.MethodTable):
    """Ignore detector and observable annotations."""

    @interp.impl(annotate.stmts.SetDetector)
    @interp.impl(annotate.stmts.SetObservable)
    def ignore_annotation(
        self,
        interp_: GeneralizedTableauInterpreter,
        frame: interp.Frame,
        stmt: annotate.stmts.SetDetector | annotate.stmts.SetObservable,
    ):
        """Return `None` for each result of the annotation."""
        return tuple(None for _ in stmt.results)
