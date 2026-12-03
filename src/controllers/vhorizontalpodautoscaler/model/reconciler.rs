use crate::crds::VReplicaSet;
use crate::kubernetes_api_objects::spec::prelude::*;
use crate::kubernetes_api_objects::spec::scale::ScaleView;
use crate::reconciler::spec::{io::*, reconciler::*};
use crate::vdeployment_controller::trusted::spec_types::VDeploymentView;
use crate::vhorizontalpodautoscaler::trusted::{spec_types::*, step::*};
use crate::vreplicaset_controller::trusted::spec_types::VReplicaSetView;
use vstd::prelude::*;

verus! {

pub struct VHorizontalPodAutoscalerReconciler {}

pub struct VHorizontalPodAutoscalerReconcileState {
    pub reconcile_step: VHorizontalPodAutoscalerReconcileStepView,
    pub scale: Option<ScaleView>,
    pub scaled_kind: Option<Kind>,
    pub nb_retry: nat,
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
        scale: None,
        scaled_kind: None,
        nb_retry: 0,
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
        VHorizontalPodAutoscalerReconcileStepView::Init => { handle_init(vrs, resp_o, state) },
        VHorizontalPodAutoscalerReconcileStepView::AfterGettingScale => {
            handle_after_getting_scale(vrs, resp_o, state)
        },
        VHorizontalPodAutoscalerReconcileStepView::AfterComputingDesiredReplicas(
            desired_replicas,
        ) => { handle_after_computing_desired_replicas(vrs, resp_o, state, desired_replicas) },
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
    let target = vhpa.spec.scale_target_ref;
    let namespace = vhpa.metadata.namespace.unwrap();

    let target_kind_o: Option<Kind> = if target.kind == "VDeployment"@ {
        Some(VDeploymentView::kind())
    } else if target.kind == "VReplicaSet"@ {
        Some(VReplicaSetView::kind())
    } else {
        None
    };

    match target_kind_o {
        Some(target_kind) => {
            let req = APIRequest::GetScaleRequest(
                GetScaleRequest {
                    key: ObjectRef { kind: target_kind, name: target.name, namespace },
                },
            );
            let state_prime = VHorizontalPodAutoscalerReconcileState {
                reconcile_step: VHorizontalPodAutoscalerReconcileStepView::AfterGettingScale,
                scaled_kind: Some(target_kind),
                ..state
            };
            (state_prime, Some(RequestView::KRequest(req)))
        },
        _ => {
            let state_prime = VHorizontalPodAutoscalerReconcileState {
                reconcile_step: VHorizontalPodAutoscalerReconcileStepView::Error,
                ..state
            };
            (state_prime, None)
        },
    }
}

pub open spec fn handle_after_getting_scale(
    vhpa: VHorizontalPodAutoscalerView,
    resp_o: Option<ResponseView<VoidERespView>>,
    state: VHorizontalPodAutoscalerReconcileState,
) -> (VHorizontalPodAutoscalerReconcileState, Option<RequestView<VoidEReqView>>) {
    if !(is_some_k_get_scale_resp_view(resp_o) && extract_some_k_get_scale_resp_view(resp_o) is Ok) {
        (error_state(state), None)
    } else {
        let scale = extract_some_k_get_scale_resp_view(resp_o)->Ok_0;
        match scale.spec {
            Some(spec) => {
                let current_replicas = match spec.replicas { Some(r) => r, _ => 0 };
                let min_replicas = match vhpa.spec.min_replicas { Some(m) => m, _ => 1 };  // 1 by default
                let max_replicas = vhpa.spec.max_replicas;

                let desired_replicas =
                    if current_replicas > max_replicas { max_replicas }
                    else if current_replicas < min_replicas { min_replicas }
                    else { current_replicas };
                let needs_metric_computation =
                    !(current_replicas > max_replicas || current_replicas < min_replicas);

                if !needs_metric_computation {
                    let state_next = VHorizontalPodAutoscalerReconcileState {
                        reconcile_step: VHorizontalPodAutoscalerReconcileStepView::AfterComputingDesiredReplicas(desired_replicas),
                        scale: Some(scale),
                        ..state
                    };
                    (state_next, None)
                } else {
                    // TODO calcul via métriques, ignoré pour l'instant
                    (temporary_state(state), None)
                }
            },
            // TODO => vérifier que le contrôleur Go fait aussi ça
            _ => (error_state(state), None),
        }
    }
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
pub open spec fn temporary_state(state: VHorizontalPodAutoscalerReconcileState) -> (state_prime:
    VHorizontalPodAutoscalerReconcileState) {
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStepView::Done,
        ..state
    }
}

pub open spec fn error_state(state: VHorizontalPodAutoscalerReconcileState) -> (state_prime:
    VHorizontalPodAutoscalerReconcileState) {
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStepView::Error,
        ..state
    }
}

} // verus!
