use crate::kubernetes_api_objects::spec::prelude::*;
use crate::reconciler::spec::{io::*, reconciler::*};
use crate::vhorizontalpodautoscaler::trusted::{spec_types::*, step::*};
use vstd::prelude::*;

verus! {

pub struct VHorizontalPodAutoscalerReconciler {}

pub struct VHorizontalPodAutoscalerReconcileState {
    pub reconcile_step: VHorizontalPodAutoscalerReconcileStepView,
}

impl Reconciler<
    VHorizontalPodAutoscalerReconcileState,
    VHorizontalPodAutoscalerView,
    VoidEReqView,
    VoidERespView,
> for VHorizontalPodAutoscalerReconciler {
    open spec fn reconcile_init_state() -> VHorizontalPodAutoscalerReconcileState {
        reconcile_init_state()
    }

    open spec fn reconcile_core(
        vrs: VHorizontalPodAutoscalerView,
        resp_o: Option<ResponseView<VoidERespView>>,
        state: VHorizontalPodAutoscalerReconcileState,
    ) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
        reconcile_core(vrs, resp_o, state)
    }

    open spec fn reconcile_done(state: VHorizontalPodAutoscalerReconcileState) -> bool {
        reconcile_done(state)
    }

    open spec fn reconcile_error(state: VHorizontalPodAutoscalerReconcileState) -> bool {
        reconcile_error(state)
    }
}

pub open spec fn reconcile_init_state() -> VHorizontalPodAutoscalerReconcileState {
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStepView::Init,
    }
}

pub open spec fn reconcile_done(state: VHorizontalPodAutoscalerReconcileState) -> bool {
    match state.reconcile_step {
        VHorizontalPodAutoscalerReconcileStepView::Done => true,
        _ => false,
    }
}

pub open spec fn reconcile_error(state: VHorizontalPodAutoscalerReconcileState) -> bool {
    match state.reconcile_step {
        VHorizontalPodAutoscalerReconcileStepView::Error => true,
        _ => false,
    }
}

// TODO
pub open spec fn reconcile_core(
    vrs: VHorizontalPodAutoscalerView,
    resp_o: Option<ResponseView<VoidERespView>>,
    state: VHorizontalPodAutoscalerReconcileState,
) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
    match state.reconcile_step {
        VHorizontalPodAutoscalerReconcileStepView::Init => {
            handle_init(vrs, resp_o, state)
        },
        VHorizontalPodAutoscalerReconcileStepView::AfterGettingScale => {
            handle_after_getting_scale(vrs, resp_o, state)
        },
        VHorizontalPodAutoscalerReconcileStepView::AfterComputingDesiredReplicas(desired_replicas) => {
            handle_after_computing_desired_replicas(vrs, resp_o, state, desired_replicas)
        },
        VHorizontalPodAutoscalerReconcileStepView::AfterAttemptingRetry(desired_replicas) => {
            handle_after_attempting_retry(vrs, resp_o, state, desired_replicas)
        },
        VHorizontalPodAutoscalerReconcileStepView::AfterRefreshingScale(desired_replicas) => {
            handle_after_refreshing_scale(vrs, resp_o, state, desired_replicas)
        },
        _ => {
            // Done / Error : états terminaux, reconcile_core n'est plus appelé
            (state, None)
        },
    }
}

pub open spec fn handle_init(
    vhpa: VHorizontalPodAutoscalerView,
    resp_o: Option<ResponseView<VoidERespView>>,
    state: VHorizontalPodAutoscalerReconcileState,
) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
    // TODO : résoudre scale_target_ref (VDeployment / VReplicaSet), sinon error_state
    // TODO : envoyer GetScale et passer à AfterGettingScale
    (temporary_state(state), None)
}

pub open spec fn handle_after_getting_scale(
    vhpa: VHorizontalPodAutoscalerView,
    resp_o: Option<ResponseView<VoidERespView>>,
    state: VHorizontalPodAutoscalerReconcileState,
) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
    // TODO
    (temporary_state(state), None)
}

pub open spec fn handle_after_computing_desired_replicas(
    vhpa: VHorizontalPodAutoscalerView,
    resp_o: Option<ResponseView<VoidERespView>>,
    state: VHorizontalPodAutoscalerReconcileState,
    desired_replicas: int,
) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
    // TODO
    (temporary_state(state), None)
}

pub open spec fn handle_after_attempting_retry(
    vhpa: VHorizontalPodAutoscalerView,
    resp_o: Option<ResponseView<VoidERespView>>,
    state: VHorizontalPodAutoscalerReconcileState,
    desired_replicas: int,
) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
    // TODO
    (temporary_state(state), None)
}

pub open spec fn handle_after_refreshing_scale(
    vhpa: VHorizontalPodAutoscalerView,
    resp_o: Option<ResponseView<VoidERespView>>,
    state: VHorizontalPodAutoscalerReconcileState,
    desired_replicas: int,
) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
    // TODO
    (temporary_state(state), None)
}

// TODO : à supprimer une fois toutes les étapes de reconcile_core écrites
pub open spec fn temporary_state(state: VHorizontalPodAutoscalerReconcileState) -> (state_prime: VHorizontalPodAutoscalerReconcileState)
{
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStepView::Done,
        ..state
    }
}


pub open spec fn error_state(state: VHorizontalPodAutoscalerReconcileState) -> (state_prime: VHorizontalPodAutoscalerReconcileState)
{
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStepView::Error,
        ..state
    }
}
} // verus!
